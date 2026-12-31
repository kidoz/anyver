//! Exercise the same parser and evaluator as `satisfies()`.
use crate::parser::Ecosystem;
use crate::ranges::RangeSet;

#[test]
fn test_comparison_operators_and_whitespace() {
    for (spec, expected) in [
        ("  >= 1.0  ", [false, true, true]),
        ("<=1.0", [true, true, false]),
        (">1.0", [false, false, true]),
        (" < 1.0 ", [true, false, false]),
        ("==1.0", [false, true, false]),
        ("!=1.0", [true, false, true]),
    ] {
        let range = RangeSet::parse(spec, Ecosystem::Generic).unwrap();
        assert_eq!(["0", "1.0", "2"].map(|v| range.contains(v).unwrap()), expected, "{spec}");
    }
}

#[test]
fn test_constraint_errors() {
    for spec in ["1.0.0", "", ">", "<=", "1.0=2.0", "[1.0,<<2.0)"] {
        assert!(RangeSet::parse(spec, Ecosystem::Generic).is_err(), "{spec}");
    }
}
