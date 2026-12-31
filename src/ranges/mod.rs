//! Ecosystem-aware version range parsing and set operations.
//!
//! This module keeps range semantics in pure Rust. The Python layer only
//! translates arguments and errors.

mod expansion;
mod intersection;
mod interval;
mod maven;
mod native;
mod semver;
mod syntax;

use crate::parser::Ecosystem;
use crate::strategies::{ParsedRepr, RangeDomain, parse_for_ecosystem};
use expansion::{expand_token, npm_hyphen_ranges};
use interval::Interval;
use semver::SemverBranch;
use std::cmp::Ordering;
use syntax::{split_branch, validate_bound};

#[derive(Debug)]
pub(crate) enum RangeError {
    Syntax(String),
    Version(String),
    EcosystemMismatch,
}

impl std::fmt::Display for RangeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax(reason) | Self::Version(reason) => f.write_str(reason),
            Self::EcosystemMismatch => {
                f.write_str("cannot intersect ranges from different ecosystems")
            }
        }
    }
}

impl std::error::Error for RangeError {}

impl From<RangeError> for String {
    fn from(error: RangeError) -> Self {
        match error {
            RangeError::Syntax(reason) | RangeError::Version(reason) => reason,
            RangeError::EcosystemMismatch => error.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RangeOp {
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Ne,
}

impl RangeOp {
    fn from_lower(inclusive: bool) -> Self {
        if inclusive { Self::Ge } else { Self::Gt }
    }

    fn from_upper(inclusive: bool) -> Self {
        if inclusive { Self::Le } else { Self::Lt }
    }

    fn matches(self, ordering: Ordering) -> bool {
        match self {
            Self::Gt => ordering.is_gt(),
            Self::Ge => !ordering.is_lt(),
            Self::Lt => ordering.is_lt(),
            Self::Le => !ordering.is_gt(),
            Self::Eq => ordering.is_eq(),
            Self::Ne => !ordering.is_eq(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Comparator {
    op: RangeOp,
    version: String,
}

#[derive(Debug)]
pub(crate) struct RangeSet {
    ecosystem: Ecosystem,
    branches: Vec<Branch>,
}

#[derive(Debug)]
enum Branch {
    Semver(SemverBranch),
    Other(Interval),
}

impl RangeSet {
    pub(crate) fn ecosystem(&self) -> Ecosystem {
        self.ecosystem
    }

    pub(crate) fn parse(input: &str, ecosystem: Ecosystem) -> Result<Self, RangeError> {
        let mut branches = Vec::new();
        for branch in input.split("||") {
            let tokens = split_branch(branch);
            let tokens =
                if ecosystem == Ecosystem::Npm { npm_hyphen_ranges(tokens) } else { tokens };
            // A branch with no tokens is an *absent* constraint, not an
            // unconstrained one. Silently treating it as "matches everything"
            // turns a blank range into a universal match, which is the wrong
            // direction to fail in for vulnerability matching — `*` is the way
            // to say "any version".
            if tokens.is_empty() {
                return Err(RangeError::Syntax(format!(
                    "empty range: '{input}'; use '*' to match every version"
                )));
            }
            let mut clauses = Vec::new();
            for token in tokens {
                let expanded = expand_token(&token, ecosystem).map_err(RangeError::Syntax)?;
                for clause in expanded {
                    validate_bound(&clause.version).map_err(RangeError::Syntax)?;
                    clauses.push(clause);
                }
            }
            branches.push(
                if matches!(ecosystem.range_domain(), RangeDomain::Semver | RangeDomain::Npm) {
                    Branch::Semver(
                        SemverBranch::compile(ecosystem, clauses).map_err(RangeError::Version)?,
                    )
                } else {
                    Branch::Other(
                        Interval::compile(ecosystem, clauses).map_err(RangeError::Version)?,
                    )
                },
            );
        }
        Ok(Self { ecosystem, branches })
    }

    pub(crate) fn contains(&self, version: &str) -> Result<bool, RangeError> {
        let target = parse_for_ecosystem(self.ecosystem, version).map_err(RangeError::Version)?;
        Ok(self.branches.iter().any(|branch| match (branch, &target) {
            (Branch::Semver(bounds), ParsedRepr::Semver(value)) => bounds.contains(value),
            (Branch::Other(bounds), _) => bounds.contains(&target),
            _ => false,
        }))
    }

    pub(crate) fn intersects(&self, other: &Self) -> Result<bool, RangeError> {
        if self.ecosystem != other.ecosystem {
            return Err(RangeError::EcosystemMismatch);
        }
        Ok(self.branches.iter().any(|left| {
            other.branches.iter().any(|right| match (left, right) {
                (Branch::Semver(a), Branch::Semver(b)) => a.intersects(b),
                (Branch::Other(a), Branch::Other(b)) => a.intersects(b, self.ecosystem),
                _ => false,
            })
        }))
    }
}
