//! Per-ecosystem version parsing and comparison strategies.
//!
//! This `mod.rs` is a thin facade. The implementation is split by
//! responsibility — see `.agents/contexts/conventions/RUST_CODE_DECOMPOSITION.md`:
//!
//! - `generic`    — generic segment comparator (`cmp_parsed`, `cmp_segments`)
//! - `semver`     — strict `SemVer` (also Go, crates.io, Hex, Swift, npm)
//! - `pep440`     — PEP 440 incl. local-version labels
//! - `debian`     — dpkg `verrevcmp` (and the shared epoch splitter)
//! - `rpm`        — RPM `rpmvercmp`
//! - `maven`      — Apache Maven `ComparableVersion`
//! - `hackage`      — dotted numeric package versions
//! - `jdk`          — Java runtime version strings
//! - `android`      — Android security-bulletin versions (`branch:spl`)
//! - `bitnami`      — Bitnami container image tags
//! - `validators` — per-ecosystem input preconditions
//! - `registry`   — `ParsedRepr`, ecosystem dispatch
//!
//! The registry owns parsing, native comparison, portable keys and version
//! views. Collections and advisory timelines share its total ordering.

mod alpine;
mod android;
mod arch;
mod bitnami;
mod cpan;
mod debian;
mod generic;
mod hackage;
mod homebrew;
mod jdk;
mod maven;
mod nuget;
mod pep440;
mod registry;
mod rpm;
mod ruby;
mod semver;
mod validators;

/// Portable lexicographic key: signed rank, full-width number, and text.
/// Comparisons are meaningful only within the same ecosystem.
pub(crate) type SortKey = Vec<(i32, u64, String)>;

pub(crate) use bitnami::bitnami_app_version;
pub(crate) use generic::*;
pub(crate) use maven::{MAX_DEPTH as MAVEN_MAX_DEPTH, MavenToken};
pub(crate) use pep440::compatible_upper_bound;
pub(crate) use registry::*;

// `parser`/`debian`/`rpm`/`semver` internals are otherwise reached only through
// the strategy dispatch, but the crate's unit tests (`mod tests`, via
// `crate::strategies::*`) call a handful of the raw comparators directly.
#[cfg(test)]
pub(crate) use debian::verrevcmp;
#[cfg(test)]
pub(crate) use maven::parse_maven;
#[cfg(test)]
pub(crate) use rpm::rpmverscmp;
#[cfg(test)]
pub(crate) use semver::parse_semver_strict;
pub(crate) use semver::{SemVer, cmp_semver_strict};
