//! Intersection witnesses for domains with discrete or non-transitive order.
use super::interval::Interval;
use crate::parser::Ecosystem;
use crate::strategies::{ParsedRepr, RangeDomain, Successor, parse_for_ecosystem};
use std::collections::HashSet;

impl Interval {
    pub(super) fn intersects(&self, other: &Self, eco: Ecosystem) -> bool {
        let accepts = |v| self.contains(v) && other.contains(v);
        if self.equals.iter().chain(&other.equals).any(accepts) {
            return true;
        }
        let domain = eco.range_domain();
        if domain == RangeDomain::Native {
            return self.native_intersection(other, eco);
        }
        if !self.equals.is_empty() || !other.equals.is_empty() {
            return false;
        }
        let lower = self.lower.iter().chain(&other.lower).max_by(|a, b| a.0.compare(&b.0));
        if domain == RangeDomain::Hackage {
            // Cabal compares numeric vectors lexicographically. Appending a
            // zero gives the immediate successor, including after exclusions.
            let mut parts = match lower {
                Some((ParsedRepr::Hackage(parts), _)) => parts.clone(),
                _ => vec![0],
            };
            // Only a contiguous run of excluded zero extensions can
            // postpone the first witness. Inspect each exclusion once.
            let excluded_lengths: HashSet<_> = self
                .excluded
                .iter()
                .chain(&other.excluded)
                .filter_map(|v| match v {
                    ParsedRepr::Hackage(xs)
                        if xs
                            .strip_prefix(parts.as_slice())
                            .is_some_and(|tail| tail.iter().all(|n| *n == 0)) =>
                    {
                        Some(xs.len())
                    }
                    _ => None,
                })
                .collect();
            if self
                .lower
                .iter()
                .chain(&other.lower)
                .any(|(v, inc)| !inc && matches!(v, ParsedRepr::Hackage(xs) if xs == &parts))
            {
                parts.push(0);
            }
            while excluded_lengths.contains(&parts.len()) {
                parts.push(0);
            }
            let candidate = ParsedRepr::Hackage(parts);
            return self.contains(&candidate) && other.contains(&candidate);
        }
        let upper = self.upper.iter().chain(&other.upper).min_by(|a, b| a.0.compare(&b.0));
        let minimum = match domain {
            RangeDomain::Interval { minimum: Some(text) } if lower.is_none() => {
                parse_for_ecosystem(eco, text).ok()
            }
            _ => None,
        };
        let Some(lo) = lower.map(|(v, _)| v).or(minimum.as_ref()) else {
            // With no minimum or lower bound, a finite exclusion list cannot
            // exhaust the unbounded region below the upper endpoint.
            return true;
        };
        if accepts(lo) {
            return true;
        }
        if upper.is_some_and(|(hi, _)| !lo.compare(hi).is_lt()) {
            return false;
        }
        let mut candidate = lo.clone();
        let mut step = candidate.advance();
        if matches!(step, Successor::NoImmediate) {
            return true;
        }

        // Walk only the consecutive excluded successors. Sorting here is
        // safe because these domains have transitive native comparison.
        let mut excluded: Vec<_> = self.excluded.iter().chain(&other.excluded).collect();
        excluded.sort_unstable_by(|a, b| a.compare(b));
        let mut excluded = excluded.into_iter().peekable();
        loop {
            match step {
                Successor::NoImmediate => {
                    return upper.is_none_or(|(hi, _)| candidate.compare(hi).is_lt());
                }
                Successor::Maximum => return false,
                Successor::Advanced => {}
            }
            if upper.is_some_and(|(hi, _)| candidate.compare(hi).is_gt()) {
                return false;
            }
            while excluded.next_if(|v| v.compare(&candidate).is_lt()).is_some() {}
            if excluded.next_if(|v| v.compare(&candidate).is_eq()).is_none() {
                return accepts(&candidate);
            }
            step = candidate.advance();
        }
    }
}
