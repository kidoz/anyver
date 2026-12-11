//! Bitnami container image tags: the application version orders, the rebuild
//! revision follows, and OSV records match the application version.

use super::*;
use crate::security::{OsvEvent, osv_ecosystem, osv_range_contains};

fn cmp(a: &str, b: &str) -> Ordering {
    compare_str_with_ecosystem(a, b, "bitnami").unwrap()
}

#[test]
fn test_bitnami_rebuild_ranks_above_the_release() {
    // Read as a SemVer pre-release, each rebuild would sort *below* 6.4.3.
    assert_chain(
        &["6.4.2", "6.4.3-debian-12-r0", "6.4.3-debian-12-r10", "6.4.4-debian-12-r0"],
        "bitnami",
    );
    // A bare version is the release, which is what revision 0 rebuilds.
    assert_eq!(cmp("6.4.3", "6.4.3-debian-12-r0"), Equal);
    assert_eq!(cmp("6.4.3", "6.4.3-debian-12-r10"), Less);
}

#[test]
fn test_bitnami_base_image_is_not_part_of_the_version() {
    for (tag, bare) in [
        ("6.4.3-debian-12-r10", "6.4.3-r10"),
        ("6.4.3-debian-11-r3", "6.4.3-r3"),
        ("6.4.3-ol-7-r0", "6.4.3-r0"),
        ("6.4.3-alpine-3.18-r2", "6.4.3-r2"),
    ] {
        assert_eq!(cmp(tag, bare), Equal, "{tag}");
    }
    assert_eq!(cmp("6.4.3-ol-7-r0", "6.4.3"), Equal);
    assert_eq!(cmp("6.4.3-debian-12-r10", "6.4.3"), Greater);
}

#[test]
fn test_bitnami_keeps_the_application_version_intact() {
    // What belongs to the application's own version is never cut off, and an
    // unknown base image is not guessed at.
    for version in ["1.0.0-rc-2", "2.0.0-beta-1", "3.2.1-debian", "2.4.58-ol", "latest"] {
        assert_eq!(bitnami_app_version(version), version, "{version}");
    }
    assert_eq!(bitnami_app_version("10.1.5-jdk17-debian-11-r0"), "10.1.5-jdk17");
    assert_eq!(bitnami_app_version(" 6.4.3-debian-12-r10 "), "6.4.3");
    assert_eq!(bitnami_app_version("6.4.3"), "6.4.3");
}

#[test]
fn test_bitnami_rejects_malformed_tags() {
    for invalid in ["", " ", "-r5"] {
        assert!(compare_str_with_ecosystem(invalid, "6.4.3", "bitnami").is_err(), "{invalid:?}");
    }
    for valid in ["6.4.3-debian-12-r10", "6.4.3", "latest", "6-debian-12"] {
        assert!(compare_str_with_ecosystem(valid, "6.4.3", "bitnami").is_ok(), "{valid:?}");
    }
}

#[test]
fn test_bitnami_osv_window_bounds_are_application_versions() {
    let bitnami = osv_ecosystem("Bitnami").unwrap();
    assert_eq!(bitnami, Ecosystem::Bitnami);
    let events = [OsvEvent::Introduced("6.0.0".into()), OsvEvent::Fixed("6.4.3".into())];
    assert!(osv_range_contains(bitnami, &events, "6.4.2-debian-12-r5").unwrap());
    assert!(!osv_range_contains(bitnami, &events, "6.4.3-debian-12-r0").unwrap());
    assert!(!osv_range_contains(bitnami, &events, "6.4.3-debian-12-r10").unwrap());
}
