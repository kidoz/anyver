//! Native comparisons that cannot be reduced to a single pair of endpoints.
use super::{RangeOp, interval::Interval};
use crate::parser::Ecosystem;
use crate::strategies::ParsedRepr;

impl Interval {
    pub(super) fn native_intersection(&self, other: &Self, eco: Ecosystem) -> bool {
        let accepts = |v: &ParsedRepr| self.contains(v) && other.contains(v);
        if self.retained.iter().chain(&other.retained).any(|(_, v)| accepts(v)) {
            return true;
        }
        let equality = !self.equals.is_empty() || !other.equals.is_empty();
        if !equality && self.retained.is_empty() && other.retained.is_empty() {
            return true;
        }
        match eco {
            Ecosystem::Arch => self.arch_intersection(other),
            Ecosystem::Ruby => self.ruby_intersection(other, equality),
            // Canonical Maven equality was checked before native ordering.
            Ecosystem::Maven if equality => false,
            Ecosystem::Maven => self.maven_intersection(other),
            _ => unreachable!("native predicate domain"),
        }
    }

    fn arch_intersection(&self, other: &Self) -> bool {
        // First constrain epoch + upstream, independently of pkgrel. Only
        // predicates at the selected upstream can constrain the release.
        let bounds = self
            .retained
            .iter()
            .chain(&other.retained)
            .map(|(op, v)| (*op, v))
            .chain(self.equals.iter().chain(&other.equals).map(|v| (RangeOp::Eq, v)))
            .filter_map(|(op, v)| match v {
                ParsedRepr::Arch(v) => Some((op, v)),
                _ => None,
            });
        let lower = bounds
            .clone()
            .filter(|(op, _)| matches!(op, RangeOp::Gt | RangeOp::Ge | RangeOp::Eq))
            .map(|(_, v)| v)
            .max_by(|a, b| a.upstream_cmp(b));
        let upper = bounds
            .clone()
            .filter(|(op, _)| matches!(op, RangeOp::Lt | RangeOp::Le | RangeOp::Eq))
            .map(|(_, v)| v)
            .min_by(|a, b| a.upstream_cmp(b));
        let (Some(lo), Some(hi)) = (lower, upper) else {
            return true;
        };
        let order = lo.upstream_cmp(hi);
        if !order.is_eq() {
            return order.is_lt();
        }

        let bare = ParsedRepr::Arch(lo.without_release());
        if self.contains(&bare) && other.contains(&bare) {
            return true;
        }
        // Every explicit equality candidate and inclusive endpoint was
        // already tested. Only a strictly interior release can still match.
        let releases = bounds.filter(|(_, v)| lo.upstream_cmp(v).is_eq());
        if releases.clone().any(|(op, v)| {
            if v.has_release() { op == RangeOp::Eq } else { !op.matches(std::cmp::Ordering::Equal) }
        }) || self.excluded.iter().chain(&other.excluded).any(
            |v| matches!(v, ParsedRepr::Arch(a) if !a.has_release() && lo.upstream_cmp(a).is_eq()),
        ) {
            return false;
        }
        let mut lower = releases
            .clone()
            .filter(|(op, v)| v.has_release() && matches!(op, RangeOp::Gt | RangeOp::Ge));
        lower.all(|(_, a)| {
            releases
                .clone()
                .filter(|(op, v)| v.has_release() && matches!(op, RangeOp::Lt | RangeOp::Le))
                .all(|(_, b)| a.compare(b).is_lt())
        })
    }

    fn ruby_intersection(&self, other: &Self, equality: bool) -> bool {
        let bounds = self.retained.iter().chain(&other.retained).filter_map(|(op, v)| match v {
            ParsedRepr::Ruby(v) => Some((*op, v)),
            _ => None,
        });
        // Between distinct raw tuples there are arbitrarily many versions:
        // pad the lower tuple with zeros, then append a positive component.
        if !equality
            && bounds.clone().filter(|(op, _)| matches!(op, RangeOp::Ge | RangeOp::Gt)).all(
                |(_, a)| {
                    bounds
                        .clone()
                        .filter(|(op, _)| matches!(op, RangeOp::Le | RangeOp::Lt))
                        .all(|(_, b)| a.compare_raw(b).is_lt())
                },
            )
        {
            return true;
        }
        // Remaining matches must be canonical aliases of an equality or a
        // closed bound. Relative order changes only at a qualifier position.
        let lengths = std::iter::once(1)
            .chain(bounds.clone().flat_map(|(_, v)| [v.prefix_len(), v.prefix_len() + 1]));
        self.equals
            .iter()
            .chain(&other.equals)
            .chain(
                self.retained
                    .iter()
                    .chain(&other.retained)
                    .filter(|(op, _)| matches!(op, RangeOp::Le | RangeOp::Ge))
                    .map(|(_, v)| v),
            )
            .any(|v| {
                let ParsedRepr::Ruby(value) = v else {
                    return false;
                };
                lengths.clone().chain(std::iter::once(value.shortest_prefix_len())).any(|len| {
                    value.with_prefix_len(len).is_some_and(|alias| {
                        let candidate = ParsedRepr::Ruby(alias);
                        self.contains(&candidate) && other.contains(&candidate)
                    })
                })
            })
    }
}
