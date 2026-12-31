//! Compiled non-SemVer predicates.
use super::{Comparator, RangeOp};
use crate::parser::Ecosystem;
use crate::strategies::{ParsedRepr, RangeDomain, parse_for_ecosystem};
use std::cmp::Ordering;

/// A compiled conjunction. Bounds are parsed and tightened once, even when
/// an earlier OR branch would have matched the query.
#[derive(Debug, Default)]
pub(super) struct Interval {
    pub(super) lower: Option<(ParsedRepr, bool)>,
    pub(super) upper: Option<(ParsedRepr, bool)>,
    pub(super) equals: Vec<ParsedRepr>,
    pub(super) excluded: Vec<ParsedRepr>,
    // Native comparisons can be non-transitive. A tighter endpoint then
    // cannot stand in for all of the original predicates during membership.
    pub(super) retained: Vec<(RangeOp, ParsedRepr)>,
}

impl Interval {
    pub(super) fn compile(eco: Ecosystem, clauses: Vec<Comparator>) -> Result<Self, String> {
        let mut interval = Self::default();
        for clause in clauses {
            let value = parse_for_ecosystem(eco, &clause.version)?;
            if eco.range_domain() == RangeDomain::Native
                && !matches!(clause.op, RangeOp::Eq | RangeOp::Ne)
            {
                interval.retained.push((clause.op, value));
                continue;
            }
            match clause.op {
                RangeOp::Gt | RangeOp::Ge => Self::tighten(
                    &mut interval.lower,
                    value,
                    clause.op == RangeOp::Ge,
                    Ordering::Greater,
                ),
                RangeOp::Lt | RangeOp::Le => Self::tighten(
                    &mut interval.upper,
                    value,
                    clause.op == RangeOp::Le,
                    Ordering::Less,
                ),
                RangeOp::Eq => interval.equals.push(value),
                RangeOp::Ne => interval.excluded.push(value),
            }
        }
        Ok(interval)
    }

    fn tighten(
        bound: &mut Option<(ParsedRepr, bool)>,
        value: ParsedRepr,
        inclusive: bool,
        tighter: Ordering,
    ) {
        if let Some((old, closed)) = bound {
            let ord = value.compare(old);
            if ord.is_eq() {
                *closed &= inclusive;
            }
            if ord != tighter {
                return;
            }
        }
        *bound = Some((value, inclusive));
    }

    pub(super) fn contains(&self, value: &ParsedRepr) -> bool {
        self.lower
            .as_ref()
            .is_none_or(|(v, inc)| RangeOp::from_lower(*inc).matches(value.compare(v)))
            && self
                .upper
                .as_ref()
                .is_none_or(|(v, inc)| RangeOp::from_upper(*inc).matches(value.compare(v)))
            && self.retained.iter().all(|(op, v)| op.matches(value.compare(v)))
            && self.equals.iter().all(|v| value.compare(v).is_eq())
            && self.excluded.iter().all(|v| !value.compare(v).is_eq())
    }
}
