//! Maven has no transitive ordering on complete versions. At a single
//! position, however, two present items do have a total order. Search the
//! common prefixes of the bounds and handle absent tails separately.
use super::{RangeOp, interval::Interval};
use crate::strategies::{MAVEN_MAX_DEPTH, MavenToken as Token, ParsedRepr};
use std::cmp::Ordering;

#[derive(Clone, Copy)]
struct Bound<'a> {
    op: RangeOp,
    tail: &'a [Token<'a>],
}

struct Prefix<'a> {
    active: Vec<Bound<'a>>,
    depth: usize,
    last: Option<Token<'a>>,
    // A previous bound ended here. Null tokens propagate its requirement
    // until the first non-null item resolves comparison against that tail.
    required: Option<Ordering>,
}

impl Prefix<'_> {
    fn can_stop(&self) -> bool {
        self.last.is_none_or(|t| !t.sign().is_eq())
            && self.active.iter().all(|b| {
                let sign =
                    b.tail.iter().map(|t| t.sign()).find(|s| !s.is_eq()).unwrap_or(Ordering::Equal);
                b.op.matches(sign.reverse())
            })
    }

    fn allows(&self, token: Token<'_>) -> bool {
        match token {
            // A normalized list never has a null immediately before a sublist.
            Token::Descend => {
                self.depth < MAVEN_MAX_DEPTH
                    && self.last.is_none_or(|t| t == Token::Descend || !t.sign().is_eq())
            }
            Token::Qualifier(_) => self.last.is_some(),
            Token::Number(_) => true,
        }
    }
}

impl Interval {
    pub(super) fn maven_intersection(&self, other: &Self) -> bool {
        let bounds: Vec<_> = self
            .retained
            .iter()
            .chain(&other.retained)
            .map(|(op, v)| (*op, v))
            .chain(self.excluded.iter().chain(&other.excluded).map(|v| (RangeOp::Ne, v)))
            .filter_map(|(op, v)| match v {
                ParsedRepr::Maven(v) => Some((op, v.tokens())),
                _ => None,
            })
            .collect();
        let active = bounds.iter().map(|(op, tail)| Bound { op: *op, tail }).collect();
        let mut stack = vec![Prefix { active, depth: 1, last: None, required: None }];
        'prefix: while let Some(mut prefix) = stack.pop() {
            if prefix.can_stop() {
                return true;
            }
            for b in prefix.active.iter().filter(|b| b.tail.is_empty()) {
                let sign = match b.op {
                    RangeOp::Gt | RangeOp::Ge => Ordering::Greater,
                    RangeOp::Lt | RangeOp::Le => Ordering::Less,
                    RangeOp::Ne => continue,
                    RangeOp::Eq => unreachable!("equalities checked before prefix search"),
                };
                if prefix.required.is_some_and(|s| s != sign) {
                    continue 'prefix;
                }
                prefix.required = Some(sign);
            }
            prefix.active.retain(|b| !b.tail.is_empty());
            // Only tokens of the bounds and the least token of each kind
            // and sign need consideration. Any unmentioned larger token can
            // be represented by its preceding bound token with a sufficiently
            // large numeric continuation (numbers have unbounded precision).
            let mut tokens = vec![
                Token::Qualifier("alpha"),
                Token::Qualifier(""),
                Token::Qualifier("sp"),
                Token::Descend,
                Token::Number(""),
                Token::Number("1"),
            ];
            tokens.extend(prefix.active.iter().map(|b| b.tail[0]));
            tokens.sort_unstable_by(|a, b| a.compare(*b));
            tokens.dedup();
            'token: for token in tokens {
                if !prefix.allows(token) {
                    continue;
                }
                let sign = token.sign();
                if !sign.is_eq() && prefix.required.is_some_and(|s| s != sign) {
                    continue;
                }
                let mut active = Vec::new();
                for b in &prefix.active {
                    let order = token.compare(b.tail[0]);
                    if order.is_eq() {
                        active.push(Bound { op: b.op, tail: &b.tail[1..] });
                    } else if !b.op.matches(order) {
                        continue 'token;
                    }
                }
                // With no remaining ties, a null token can be followed by
                // either a positive number or a negative qualifier.
                if active.is_empty() {
                    return true;
                }
                stack.push(Prefix {
                    active,
                    depth: prefix.depth + usize::from(token == Token::Descend),
                    last: Some(token),
                    required: if sign.is_eq() { prefix.required } else { None },
                });
            }
        }
        false
    }
}
