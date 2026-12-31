//! OSV name resolution and affected-version evaluation.
use crate::parser::Ecosystem;
use crate::strategies::{OrderedVersion, ParsedRepr, bitnami_app_version, parse_for_ecosystem};
use std::cmp::Ordering;

pub(crate) const MAX_OSV_FIELD: usize = 4096;
pub(crate) const MAX_OSV_ITEMS: usize = 65_536;
pub(crate) const MAX_OSV_BYTES: usize = 4 * 1024 * 1024;

/// Map an OSV `affected.package.ecosystem` value onto a comparison algorithm.
///
/// OSV qualifies distro ecosystems with a release (`Debian:11`, `Alpine:v3.18`,
/// `Ubuntu:22.04:LTS`); only the leading name selects the algorithm.
///
/// Other ecosystems are layered on a second one and keep it after the first
/// colon. A hardened rebuild of a distro's packages orders its versions as the
/// distro does (`TuxCare:Ubuntu:18.04`, `Root:Alpine:3.21`,
/// `Docker Hardened Images:Debian:13`), so the remainder is resolved as the
/// nested ecosystem. A layered name without one names no ordering and is an
/// error, as is a nested ecosystem anyver does not know.
///
/// A name with no anyver equivalent (`OSS-Fuzz`, `ConanCenter`, …) is an
/// error. Vulnerability matching must not answer with a heuristic comparator
/// the caller never asked for; `generic` can be passed explicitly when that
/// comparison is wanted after all.
pub(crate) fn osv_ecosystem(name: &str) -> Result<Ecosystem, String> {
    if name.len() > MAX_OSV_FIELD {
        return Err("OSV ecosystem exceeds 4096 bytes".into());
    }
    let unsupported = || {
        format!(
            "unsupported OSV ecosystem '{name}'; pass ecosystem='generic' to compare with the generic comparator"
        )
    };
    let mut parts = name.split(':').map(str::trim).peekable();
    let mut layers = 0;
    let base = loop {
        let part = parts.next().ok_or_else(unsupported)?.to_ascii_lowercase();
        match part.as_str() {
            "echo" if parts.peek().is_none() => return Ok(Ecosystem::Debian),
            "echo" | "root" | "tuxcare" | "docker hardened images" | "red hat lightwell" => {
                layers += 1;
                if layers > 16 {
                    return Err("OSV ecosystem exceeds 16 layers".into());
                }
            }
            _ => break part,
        }
    };
    let ecosystem = match base.as_str() {
        "android" => Ecosystem::Android,
        "bitnami" => Ecosystem::Bitnami,
        // Raspberry Pi OS follows the Debian release it is based on, and opam
        // orders versions with dpkg's rules.
        "ubuntu" | "raspberry pi os" | "opam" => Ecosystem::Debian,
        // Distro names that only a layered name reaches (`TuxCare:RHEL:7`) are
        // listed alongside the ones OSV uses on their own.
        "rocky linux" | "almalinux" | "red hat" | "rhel" | "centos" | "centos-stream"
        | "oracle linux" | "oraclelinux" | "opensuse" | "suse" | "mageia" | "openeuler"
        | "photon os" | "azure linux" => Ecosystem::Rpm,
        "wolfi"
        | "chainguard"
        | "alpaquita"
        | "minimos"
        | "cleanstart"
        | "bellsoft hardened containers" => Ecosystem::Alpine,
        "bioconductor" => Ecosystem::Cran,
        "haskell hackage" | "ghc" => Ecosystem::Hackage,
        "swifturl" => Ecosystem::Swift,
        // Go records write module versions without the mandatory `v` prefix,
        // so they order as lenient SemVer rather than as strict Go. Kubernetes
        // records name Go modules as well, and a VS Code extension's manifest
        // version must be SemVer compatible.
        "go" | "golang" | "kubernetes" | "vscode" => Ecosystem::Semver,
        // Versions are tags: an action's `41`, a kernel's `v6.7-rc3`. No
        // stricter rule applies to either, and the generic order sorts both.
        "github actions" | "linux" => Ecosystem::Generic,
        other => Ecosystem::from_str(other).map_err(|_| unsupported())?,
    };
    Ok(ecosystem)
}

/// One entry of an OSV range's `events` list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OsvEvent {
    Introduced(String),
    Fixed(String),
    LastAffected(String),
    Limit(String),
}

#[derive(Default)]
pub(crate) struct OsvRecord {
    pub(crate) package: Option<String>,
    pub(crate) versions: Vec<String>,
    pub(crate) ranges: Vec<OsvRange>,
}

pub(crate) struct OsvRange {
    pub(crate) semver: bool,
    pub(crate) events: Vec<OsvEvent>,
}

impl OsvRecord {
    pub(crate) fn affected(&self, raw: &str, explicit: Option<Ecosystem>) -> Result<bool, String> {
        // Preserve the exact string, including a Bitnami rebuild revision.
        if self.versions.iter().any(|entry| entry == raw) {
            return Ok(true);
        }
        let resolved = match (explicit, self.package.as_deref()) {
            (Some(eco), _) => Ok(eco),
            (None, Some(name)) => osv_ecosystem(name),
            (None, None) => Ok(Ecosystem::Generic),
        };
        let app;
        let version = if resolved == Ok(Ecosystem::Bitnami) {
            app = bitnami_app_version(raw);
            &app
        } else {
            raw
        };
        if !self.versions.is_empty()
            && let Ok(eco) = resolved
            && let Ok(target) = parse_for_ecosystem(eco, version)
            && self.versions.iter().any(|entry| {
                parse_for_ecosystem(eco, entry).is_ok_and(|v| target.compare(&v).is_eq())
            })
        {
            return Ok(true);
        }
        // A record can mix package and SEMVER ranges. Parse each query at
        // most once per ordering, independently of the number of ranges.
        let mut package_target = None;
        let mut semver_target = None;
        for range in &self.ranges {
            if range.events.is_empty() {
                continue;
            }
            let (eco, slot) = if range.semver {
                (Ecosystem::Semver, &mut semver_target)
            } else {
                (resolved.clone()?, &mut package_target)
            };
            let target = slot
                .get_or_insert_with(|| parse_for_ecosystem(eco, version).map(ParsedRepr::ordered))
                .as_ref()
                .map_err(Clone::clone)?;
            if timeline_contains(eco, &range.events, target)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
pub(crate) fn osv_range_contains(
    eco: Ecosystem,
    events: &[OsvEvent],
    version: &str,
) -> Result<bool, String> {
    timeline_contains(eco, events, &parse_for_ecosystem(eco, version)?.ordered())
}

/// Evaluate one timeline in stable version order. Limits are one disjunction
/// over the whole range, so no window × limit product is ever materialized.
fn timeline_contains(
    eco: Ecosystem,
    events: &[OsvEvent],
    target: &OrderedVersion,
) -> Result<bool, String> {
    let mut timeline = Vec::with_capacity(events.len());
    let mut has_limits = false;
    let mut passes_limit = false;
    let mut unrelated_branch = false;
    let mut relevant_branch = false;
    for event in events {
        let text = match event {
            OsvEvent::Introduced(v) if v == "0" => {
                timeline.push((None, event));
                continue;
            }
            OsvEvent::Limit(v) if v == "*" => {
                passes_limit = true;
                continue;
            }
            OsvEvent::Introduced(v)
            | OsvEvent::Fixed(v)
            | OsvEvent::LastAffected(v)
            | OsvEvent::Limit(v) => v,
        };
        let mut bound = parse_for_ecosystem(eco, text)?;
        if let (ParsedRepr::Android(v), OrderedVersion::Native(ParsedRepr::Android(query))) =
            (&mut bound, target)
        {
            if !v.project_onto(query) {
                unrelated_branch = true;
                continue;
            }
            relevant_branch = true;
        }
        if matches!(event, OsvEvent::Limit(_)) {
            has_limits = true;
            passes_limit |= target.compare(&bound.ordered()).is_lt();
        } else {
            timeline.push((Some(bound.ordered()), event));
        }
    }
    if (unrelated_branch && !relevant_branch) || (has_limits && !passes_limit) {
        return Ok(false);
    }
    timeline.sort_by(|(a, _), (b, _)| match (a, b) {
        (None, None) => Ordering::Equal,
        (None, _) => Ordering::Less,
        (_, None) => Ordering::Greater,
        (Some(a), Some(b)) => a.compare(b),
    });
    // Collapse duplicate events at equal precedence (including build aliases).
    // If a window is already open, close it before reopening at this boundary.
    // Otherwise an introduction and close here form a point or an empty window.
    let mut open = None;
    for group in timeline.chunk_by(|(a, _), (b, _)| match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.compare(b).is_eq(),
        _ => false,
    }) {
        let order = group[0].0.as_ref().map_or(Ordering::Greater, |v| target.compare(v));
        let starts = group.iter().any(|(_, e)| matches!(e, OsvEvent::Introduced(_)));
        let inclusive = group.iter().any(|(_, e)| matches!(e, OsvEvent::LastAffected(_)));
        let closes = inclusive || group.iter().any(|(_, e)| matches!(e, OsvEvent::Fixed(_)));
        if closes {
            if starts && open.is_none() {
                if inclusive && order.is_eq() {
                    return Ok(true);
                }
                continue;
            }
            // An unmatched close covers the interval from negative infinity.
            if open.take().unwrap_or(true) && (order.is_lt() || inclusive && order.is_eq()) {
                return Ok(true);
            }
        }
        if starts {
            // A second distinct introduction leaves the first window unbounded.
            if open == Some(true) {
                return Ok(true);
            }
            open = Some(!order.is_lt());
        }
    }
    Ok(open.unwrap_or(false))
}
