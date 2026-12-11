//! Android security-bulletin versions: ordering and OSV windows.

use super::*;
use crate::security::{OsvEvent, osv_ecosystem, osv_range_contains};

fn cmp(a: &str, b: &str) -> Ordering {
    compare_str_with_ecosystem(a, b, "android").unwrap()
}

#[test]
fn test_android_patch_level_orders_within_a_branch() {
    assert_chain(&["15:0", "15:2026-01-01", "15:2026-06-01", "15:2026-11-01"], "android");
}

#[test]
fn test_android_bare_branch_starts_its_line() {
    // `versions` lists a branch on its own; that is the branch before any patch.
    assert_eq!(cmp("15", "15:0"), Equal);
    assert_eq!(cmp("15", "15:2026-06-01"), Less);
}

#[test]
fn test_android_branches_are_separate_lines() {
    // The colon is not an epoch: `16-qpr2` does not sort below `1`, and `12L`
    // follows `12` instead of preceding it as a text suffix would.
    assert_eq!(cmp("16-qpr2:2026-06-01", "15:2026-06-01"), Greater);
    assert_eq!(cmp("16-qpr2:2026-06-01", "1:2026-11-01"), Greater);
    assert_eq!(cmp("16-qpr2:2026-06-01", "16:2026-06-01"), Greater);
    assert_eq!(cmp("12L", "12"), Greater);
    assert_eq!(cmp("12l", "12L:0"), Equal);
}

#[test]
fn test_android_rejects_malformed_versions() {
    for invalid in ["", "  ", ":", "15:", "15:2026-06-01:extra", "15:June"] {
        assert!(compare_str_with_ecosystem(invalid, "15:0", "android").is_err(), "{invalid:?}");
    }
}

#[test]
fn test_android_trims_surrounding_space() {
    assert_eq!(cmp(" 15:2026-06-01 ", "15:2026-06-01"), Equal);
}

#[test]
fn test_android_osv_branch_window() {
    let android = osv_ecosystem("Android").unwrap();
    assert_eq!(android, Ecosystem::Android);
    let events = [OsvEvent::Introduced("15:0".into()), OsvEvent::Fixed("15:2026-06-01".into())];
    assert!(osv_range_contains(android, &events, "15:2026-05-01").unwrap());
    assert!(!osv_range_contains(android, &events, "15:2026-06-01").unwrap());
    // Another branch stays outside whatever its patch level is.
    for other in ["14:2026-05-01", "16:2026-05-01", "16-qpr2:2026-05-01", "17-next:2026-05-01"] {
        assert!(!osv_range_contains(android, &events, other).unwrap(), "{other}");
    }
}

#[test]
fn test_android_osv_kernel_entry_covers_every_branch() {
    let android = osv_ecosystem("Android").unwrap();
    let kernel = [OsvEvent::Introduced(":0".into()), OsvEvent::Fixed(":2026-08-05".into())];

    for version in ["15", "15:0", "16:2026-07-01", ":2026-07-01", "16-qpr2"] {
        assert!(osv_range_contains(android, &kernel, version).unwrap());
    }
    assert!(!osv_range_contains(android, &kernel, "16:2026-08-05").unwrap());
    let open = [OsvEvent::Introduced("15:0".into())];
    assert!(!osv_range_contains(android, &open, "16:0").unwrap());
    assert!(osv_range_contains(android, &open, "15").unwrap());
}
