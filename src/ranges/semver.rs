//! Discrete `SemVer` ranges and per-branch npm prerelease admission.
use super::{Comparator, RangeOp};
use crate::parser::Ecosystem;
use crate::strategies::{ParsedRepr, RangeDomain, SemVer, cmp_semver_strict, parse_for_ecosystem};
use std::cmp::Ordering;
use std::collections::HashSet;

/// All `SemVer` modes share the discrete version domain. Only npm restricts
/// prereleases to cores mentioned by a positive comparator in the branch.
#[derive(Debug, Default)]
pub(super) struct SemverBranch {
    lower: Option<(SemVer, bool)>,
    upper: Option<(SemVer, bool)>,
    excluded: HashSet<SemVer>,
    npm: bool,
    prerelease_cores: HashSet<(u64, u64, u64)>,
}

impl SemverBranch {
    pub(super) fn compile(eco: Ecosystem, branch: Vec<Comparator>) -> Result<Self, String> {
        let mut bounds = Self { npm: eco.range_domain() == RangeDomain::Npm, ..Self::default() };
        for clause in branch {
            let ParsedRepr::Semver(value) = parse_for_ecosystem(eco, &clause.version)? else {
                return Err("expected a SemVer bound".into());
            };
            let op = clause.op;
            if bounds.npm && value.pre.is_some() && op != RangeOp::Ne {
                bounds.prerelease_cores.insert(value.core());
            }
            if matches!(op, RangeOp::Gt | RangeOp::Ge | RangeOp::Eq) {
                Self::tighten(&mut bounds.lower, &value, op != RangeOp::Gt, Ordering::Greater);
            }
            if matches!(op, RangeOp::Lt | RangeOp::Le | RangeOp::Eq) {
                Self::tighten(&mut bounds.upper, &value, op != RangeOp::Lt, Ordering::Less);
            }
            if op == RangeOp::Ne {
                bounds.excluded.insert(value);
            }
        }
        Ok(bounds)
    }

    fn tighten(
        bound: &mut Option<(SemVer, bool)>,
        value: &SemVer,
        inclusive: bool,
        tighter: Ordering,
    ) {
        if let Some((previous, was_inclusive)) = bound {
            let ordering = cmp_semver_strict(value, previous);
            if ordering.is_eq() {
                *was_inclusive &= inclusive;
            }
            if ordering != tighter {
                return;
            }
        }
        *bound = Some((value.clone(), inclusive));
    }

    pub(super) fn contains(&self, target: &SemVer) -> bool {
        self.lower.as_ref().is_none_or(|(v, inclusive)| {
            RangeOp::from_lower(*inclusive).matches(cmp_semver_strict(target, v))
        }) && self.upper.as_ref().is_none_or(|(v, inclusive)| {
            RangeOp::from_upper(*inclusive).matches(cmp_semver_strict(target, v))
        }) && !self.excluded.contains(target)
            && (!self.npm || target.pre.is_none() || self.prerelease_cores.contains(&target.core()))
    }

    pub(super) fn intersects(&self, other: &Self) -> bool {
        let accepts = |v: &SemVer| self.contains(v) && other.contains(v);
        let first_pre = |release| SemVer { pre: Some("0".into()), ..release };
        if accepts(&SemVer::release(0, 0, 0)) || accepts(&first_pre(SemVer::release(0, 0, 0))) {
            return true;
        }
        for &(major, minor, patch) in self.prerelease_cores.intersection(&other.prerelease_cores) {
            if accepts(&SemVer { pre: Some("0".into()), ..SemVer::release(major, minor, patch) }) {
                return true;
            }
        }
        // Any remaining first match is a lower endpoint, the stable release
        // of its core, or the successor of a strict endpoint or exclusion.
        // Within a prerelease core the immediate successor of p is p.0.
        for branch in [self, other] {
            let endpoints = branch.lower.iter().map(|(v, _)| v).chain(&branch.excluded);
            for v in endpoints {
                let (major, minor, patch) = v.core();
                if accepts(v) || accepts(&SemVer::release(major, minor, patch)) {
                    return true;
                }
                let next = if let Some(pre) = &v.pre {
                    SemVer { pre: Some(format!("{pre}.0")), ..SemVer::release(major, minor, patch) }
                } else {
                    let Some(next) = v.next_release() else {
                        continue;
                    };
                    if accepts(&first_pre(next.clone())) {
                        return true;
                    }
                    next
                };
                if accepts(&next) {
                    return true;
                }
            }
        }
        false
    }
}
