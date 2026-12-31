//! Regression tests for the VERS grammar, the OSV ecosystem-name mapping and
//! event timelines, and PURL construction.

use crate::parser::Ecosystem;
use crate::security::{
    OsvEvent, Purl, Vers, osv_ecosystem, osv_range_contains, validate_purl_type,
};

// ====================================================================
// VERS — spec grammar and containment
// ====================================================================

#[test]
fn test_vers_pipe_separator() {
    let vers = Vers::parse("vers:npm/>=2.0.0|<5.0.0").unwrap();
    assert!(!vers.contains("1.0.0").unwrap());
    assert!(vers.contains("2.0.0").unwrap());
    assert!(vers.contains("3.0.0").unwrap());
    assert!(!vers.contains("5.0.0").unwrap());
    assert!(!vers.contains("9.0.0").unwrap());
}

#[test]
fn test_vers_constraints_are_a_set_not_a_conjunction() {
    // The bare `1.2.3` is an equality constraint alongside the interval.
    let vers = Vers::parse("vers:npm/1.2.3|>=2.0.0|<5.0.0").unwrap();
    assert!(vers.contains("1.2.3").unwrap());
    assert!(!vers.contains("1.5.0").unwrap());
    assert!(vers.contains("3.0.0").unwrap());
}

#[test]
fn test_vers_disjoint_windows() {
    let vers = Vers::parse("vers:npm/<1.0.0|>=2.0.0").unwrap();
    assert!(vers.contains("0.5.0").unwrap());
    assert!(!vers.contains("1.5.0").unwrap());
    assert!(vers.contains("3.0.0").unwrap());
}

#[test]
fn test_vers_exclusion_overrides_everything() {
    let vers = Vers::parse("vers:npm/>=1.0.0|<5.0.0|!=2.0.0").unwrap();
    assert!(vers.contains("1.5.0").unwrap());
    assert!(!vers.contains("2.0.0").unwrap());
}

#[test]
fn test_vers_pypi_scheme() {
    let vers = Vers::parse("vers:pypi/>=1.0|<2.0").unwrap();
    assert_eq!(vers.ecosystem, Ecosystem::Pep440);
    assert!(vers.contains("1.5").unwrap());
    assert!(!vers.contains("2.0").unwrap());
}

#[test]
fn test_vers_scheme_names_round_trip() {
    for eco in [
        Ecosystem::Pep440,
        Ecosystem::Debian,
        Ecosystem::Ruby,
        Ecosystem::Go,
        Ecosystem::Crates,
        Ecosystem::Alpine,
        Ecosystem::Npm,
        Ecosystem::Maven,
    ] {
        let scheme = eco.vers_scheme();
        assert_eq!(Ecosystem::from_str(scheme).unwrap(), eco, "scheme '{scheme}' must round-trip");
    }
}

#[test]
fn test_vers_renders_canonically() {
    // Comma-joined legacy input still parses, and re-renders with `|` and the
    // spec's scheme name.
    let vers = Vers::new(Ecosystem::Pep440, ">=1.0.0,<2.0.0").unwrap();
    assert_eq!(vers.to_vers(), "vers:pypi/>=1.0.0|<2.0.0");
}

#[test]
fn test_vers_wildcard() {
    let vers = Vers::parse("vers:npm/*").unwrap();
    assert!(vers.contains("0.0.1").unwrap());
    assert!(vers.contains("99.0.0").unwrap());
    assert_eq!(vers.to_vers(), "vers:npm/*");
}

#[test]
fn test_vers_empty_range_rejected() {
    assert!(Vers::parse("vers:npm/").is_err());
    assert!(Vers::parse("vers:npm/  ").is_err());
}

#[test]
fn test_vers_requires_prefix_and_scheme() {
    assert!(Vers::parse("npm/>=1.0").is_err());
    assert!(Vers::parse("vers:npm").is_err());
    assert!(Vers::parse("vers:nosuchthing/>=1.0").is_err());
}

// ====================================================================
// OSV ecosystem names
// ====================================================================

fn osv(name: &str) -> Ecosystem {
    osv_ecosystem(name).unwrap_or_else(|error| panic!("{name}: {error}"))
}

#[test]
fn test_osv_ecosystem_pypi() {
    assert_eq!(osv("PyPI"), Ecosystem::Pep440);
}

#[test]
fn test_osv_ecosystem_strips_release_suffix() {
    assert_eq!(osv("Debian:11"), Ecosystem::Debian);
    assert_eq!(osv("Alpine:v3.18"), Ecosystem::Alpine);
    assert_eq!(osv("Ubuntu:22.04:LTS"), Ecosystem::Debian);
    assert_eq!(osv("Rocky Linux:8"), Ecosystem::Rpm);
}

#[test]
fn test_osv_ecosystem_known_names() {
    assert_eq!(osv("npm"), Ecosystem::Npm);
    assert_eq!(osv("crates.io"), Ecosystem::Crates);
    assert_eq!(osv("RubyGems"), Ecosystem::Ruby);
    assert_eq!(osv("Packagist"), Ecosystem::Composer);
    assert_eq!(osv("Wolfi"), Ecosystem::Alpine);
    assert_eq!(osv("Bioconductor"), Ecosystem::Cran);
    assert_eq!(osv("Haskell Hackage"), Ecosystem::Hackage);
}

#[test]
fn test_osv_go_orders_as_lenient_semver() {
    // OSV writes Go module versions without the mandatory `v` prefix.
    assert_eq!(osv("Go"), Ecosystem::Semver);
    let affected = [OsvEvent::Introduced("1.2.0".into()), OsvEvent::Fixed("1.2.4".into())];

    assert!(osv_range_contains(osv("Go"), &affected, "v1.2.2").unwrap());
    assert!(osv_range_contains(osv("Go"), &affected, "1.2.2").unwrap());
    assert!(!osv_range_contains(osv("Go"), &affected, "1.2.4").unwrap());
}

#[test]
fn test_osv_ecosystem_unknown_is_an_error() {
    // An unmapped ecosystem must not silently fall back to a heuristic
    // comparator; the caller opts into `generic` explicitly instead.
    for name in ["OSS-Fuzz", "ConanCenter"] {
        let error = osv_ecosystem(name).unwrap_err();
        assert!(error.contains("unsupported OSV ecosystem"), "{name}: {error}");
        assert!(error.contains("ecosystem='generic'"), "{name}: {error}");
    }
}

#[test]
fn test_osv_ecosystem_nested_names() {
    assert_eq!(osv("Root:PyPI"), Ecosystem::Pep440);
    assert_eq!(osv("Echo:Maven"), Ecosystem::Maven);
    assert_eq!(osv("Red Hat Lightwell:NuGet"), Ecosystem::Nuget);
    assert_eq!(osv("Raspberry Pi OS:12"), Ecosystem::Debian);
    assert_eq!(osv("CentOS:6"), Ecosystem::Rpm);
    assert_eq!(osv("opam"), Ecosystem::Debian);
    assert_eq!(osv("GHC"), Ecosystem::Hackage);
    assert_eq!(osv("Kubernetes"), Ecosystem::Semver);
    assert_eq!(osv("VSCode"), Ecosystem::Semver);
    assert_eq!(osv("GitHub Actions"), Ecosystem::Generic);
    assert_eq!(osv("Linux"), Ecosystem::Generic);
    // Nested names as the records write them.
    assert_eq!(osv("TuxCare:CentOS-Stream:8"), Ecosystem::Rpm);
    assert_eq!(osv("TuxCare:RHEL:7"), Ecosystem::Rpm);
    assert_eq!(osv("TuxCare:npm"), Ecosystem::Npm);
    assert_eq!(osv("Root:Ubuntu:22.04"), Ecosystem::Debian);
    assert_eq!(osv("BellSoft Hardened Containers:stream"), Ecosystem::Alpine);
}

#[test]
fn test_osv_layered_name_needs_a_known_base() {
    // Without the nested ecosystem there is nothing to order the versions by,
    // and the error names the whole input, not just the unknown part.
    for name in [
        "TuxCare",
        "Root",
        "Docker Hardened Images",
        "Red Hat Lightwell",
        "TuxCare:NoSuchDistro:1",
        "Root:OSS-Fuzz",
    ] {
        let error = osv_ecosystem(name).unwrap_err();
        assert!(error.contains("unsupported OSV ecosystem"), "{name}: {error}");
        assert!(error.contains(name), "{name}: {error}");
    }
}

#[test]
fn test_osv_rebuilds_order_versions_like_the_distro() {
    // Version strings as the records write them: a vulnerable release and the
    // rebuild that fixes it.
    let cases = [
        (
            "TuxCare:Ubuntu:16.04",
            Ecosystem::Debian,
            "1.0.2g-1ubuntu4.21",
            "1.0.2g-1ubuntu4.21+tuxcare.els2",
        ),
        (
            "TuxCare:CentOS:8.4",
            Ecosystem::Rpm,
            "1:1.1.1g-15.el8.4.tuxcare.els1",
            "1:1.1.1g-15.el8.4.tuxcare.els2",
        ),
        (
            "TuxCare:OracleLinux:6",
            Ecosystem::Rpm,
            "1.0.1e-60.0.1.el6.cloudlinux.ol.els",
            "1.0.1e-62.el6.cloudlinux.els6",
        ),
        ("Azure Linux:3", Ecosystem::Rpm, "1.1.1k-28", "1.1.1k-29"),
        ("Root:Alpine:3.17", Ecosystem::Alpine, "3.0.19-r00077", "3.0.19-r00079"),
        (
            "Root:Debian:11",
            Ecosystem::Debian,
            "1.1.1w-0+deb11u8.aikido.4",
            "1.1.1w-0+deb11u8.aikido.5",
        ),
        ("Echo", Ecosystem::Debian, "3.5.0+e2", "3.5.0+e3"),
        ("Docker Hardened Images:Alpine:3.23", Ecosystem::Alpine, "3.5.7-r0", "3.5.9-r2"),
        (
            "Docker Hardened Images:Debian:13",
            Ecosystem::Debian,
            "3.5.7-1~deb13u2+dhi0",
            "3.5.7-1~deb13u3+dhi0",
        ),
        ("CleanStart", Ecosystem::Alpine, "1.1.1a-r0", "1.1.1j-r0"),
        ("BellSoft Hardened Containers:23", Ecosystem::Alpine, "3.0.10-r0", "3.0.12-r5"),
    ];
    for (name, ecosystem, vulnerable, fixed) in cases {
        assert_eq!(osv(name), ecosystem, "{name}");
        let events = [OsvEvent::Introduced("0".into()), OsvEvent::Fixed(fixed.into())];
        assert!(
            osv_range_contains(ecosystem, &events, vulnerable).unwrap(),
            "{name}: {vulnerable}"
        );
        assert!(
            !osv_range_contains(ecosystem, &events, fixed).unwrap(),
            "{name}: {fixed} is the fix"
        );
    }
}

#[test]
fn test_osv_debian_rebuild_suffix_needs_the_debian_order() {
    // The suffix is what makes the rebuild newer. The generic order drops
    // everything after `+` and reports the vulnerable release as fixed.
    let rebuilds = [
        ("1.0.2g-1ubuntu4.21", "1.0.2g-1ubuntu4.21+tuxcare.els2"),
        ("3.5.0+e2", "3.5.0+e3"),
        ("1.1.1w-0+deb11u8.aikido.4", "1.1.1w-0+deb11u8.aikido.5"),
    ];
    for (vulnerable, fixed) in rebuilds {
        let events = [OsvEvent::Fixed(fixed.into())];
        assert!(
            osv_range_contains(Ecosystem::Debian, &events, vulnerable).unwrap(),
            "{vulnerable}"
        );
        assert!(
            !osv_range_contains(Ecosystem::Generic, &events, vulnerable).unwrap(),
            "{vulnerable}"
        );
    }
}

#[test]
fn test_osv_linux_orders_kernel_tags() {
    // Kernel records list git tags with the `v` prefix; a version without it
    // names the same release.
    let linux = osv("Linux");
    let events = [OsvEvent::Introduced("v6.1.75".into()), OsvEvent::Fixed("v6.1.76".into())];
    assert!(osv_range_contains(linux, &events, "6.1.75").unwrap());
    assert!(osv_range_contains(linux, &events, "v6.1.75").unwrap());
    assert!(!osv_range_contains(linux, &events, "v6.1.76").unwrap());
}

#[test]
fn test_osv_github_actions_versions_are_tags() {
    let actions = osv("GitHub Actions");
    let events = [OsvEvent::Introduced("0".into()), OsvEvent::Fixed("41".into())];
    assert!(osv_range_contains(actions, &events, "40").unwrap());
    assert!(!osv_range_contains(actions, &events, "41").unwrap());
}

// ====================================================================
// OSV event timelines
// ====================================================================

fn affected(ecosystem: Ecosystem, events: &[OsvEvent], version: &str) -> bool {
    osv_range_contains(ecosystem, events, version).unwrap()
}

fn introduced(version: &str) -> OsvEvent {
    OsvEvent::Introduced(version.into())
}
fn fixed(version: &str) -> OsvEvent {
    OsvEvent::Fixed(version.into())
}
fn limit(version: &str) -> OsvEvent {
    OsvEvent::Limit(version.into())
}

#[test]
fn test_osv_limit_gates_the_whole_range() {
    // A version is affected only when it sorts before at least one listed
    // limit, whatever window it falls in. A later `introduced` does not make
    // versions above the limit affected again.
    let events = [introduced("0"), limit("5.2.0"), introduced("6.0.0"), fixed("6.0.3")];
    let npm = Ecosystem::Npm;
    assert!(affected(npm, &events, "4.0.0"));
    assert!(!affected(npm, &events, "5.2.0"));
    assert!(!affected(npm, &events, "5.9.9"));
    assert!(!affected(npm, &events, "6.0.0"));
    assert!(!affected(npm, &events, "6.0.1"));
    assert!(!affected(npm, &events, "6.0.3"));
}

#[test]
fn test_osv_limit_gates_every_window_wherever_it_is_listed() {
    let npm = Ecosystem::Npm;
    let leading = [limit("0.5.0"), introduced("1.0.0"), fixed("2.0.0")];
    assert!(!affected(npm, &leading, "1.5.0"));
    assert!(!affected(npm, &leading, "0.2.0"));
    let trailing = [introduced("0"), fixed("1.0.0"), introduced("2.0.0"), limit("0.5.0")];
    assert!(affected(npm, &trailing, "0.2.0"));
    assert!(!affected(npm, &trailing, "0.7.0"));
    assert!(!affected(npm, &trailing, "2.5.0"));
}

#[test]
fn test_osv_limit_gate_does_not_replace_the_window() {
    // Sorting before the limit is necessary, not sufficient: the version must
    // also fall in a window.
    let events = [introduced("2.0.0"), fixed("3.0.0"), limit("5.0.0")];
    let npm = Ecosystem::Npm;
    assert!(!affected(npm, &events, "1.0.0"));
    assert!(affected(npm, &events, "2.5.0"));
    assert!(!affected(npm, &events, "3.0.0"));
}

#[test]
fn test_osv_version_needs_to_precede_a_single_limit() {
    let events = [introduced("2.0.0"), limit("3.0.0"), limit("2.1.0")];
    let npm = Ecosystem::Npm;
    assert!(affected(npm, &events, "2.9.9"));
    assert!(!affected(npm, &events, "3.0.0"));
}

#[test]
fn test_osv_star_limit_lifts_every_limit() {
    let events = [limit("*"), introduced("0"), fixed("1.0.0"), introduced("2.0.0"), limit("2.1.0")];
    let npm = Ecosystem::Npm;
    assert!(affected(npm, &events, "0.9.0"));
    assert!(affected(npm, &events, "2.9.9"));
    assert!(!affected(npm, &events, "1.5.0"));
}

#[test]
fn test_osv_invalid_limit_is_an_error() {
    let events = [introduced("0"), limit("not-a-version")];
    assert!(osv_range_contains(Ecosystem::Npm, &events, "1.0.0").is_err());
}

#[test]
fn test_osv_events_are_sorted_before_evaluation() {
    // A `fixed` listed before its `introduced` still reads as one window.
    let events = [fixed("1.2.0"), introduced("1.0.0")];
    let npm = Ecosystem::Npm;
    assert!(!affected(npm, &events, "0.5.0"));
    assert!(affected(npm, &events, "1.1.0"));
    assert!(!affected(npm, &events, "2.0.0"));
}

#[test]
fn test_osv_equal_versions_resolve_against_open_window() {
    // Branch boundaries that share a version stay closed-then-opened, and a
    // window that opens and closes on one version stays empty.
    let npm = Ecosystem::Npm;
    let branches = [introduced("0"), fixed("1.0.0"), introduced("1.0.0"), fixed("2.0.0")];
    assert!(affected(npm, &branches, "0.9.0"));
    assert!(affected(npm, &branches, "1.0.0"));
    assert!(!affected(npm, &branches, "2.0.0"));
    let empty = [introduced("1.0.0"), fixed("1.0.0")];
    assert!(!affected(npm, &empty, "1.0.0"));
    assert!(!affected(npm, &empty, "9.0.0"));
}

#[test]
fn test_osv_maven_timeline_does_not_panic() {
    // Maven's comparator has a cycle; sorting must tolerate it.
    let events =
        [introduced("1-foo.sp-0"), introduced("1-foo-alpha"), fixed("1-foo"), introduced("1")];
    assert!(osv_range_contains(Ecosystem::Maven, &events, "1.0.0").is_ok());
}

#[test]
fn test_osv_invalid_event_version_is_an_error() {
    let events = [introduced("not-a-version")];
    assert!(osv_range_contains(Ecosystem::Npm, &events, "1.0.0").is_err());
}

// ====================================================================
// PURL
// ====================================================================

#[test]
fn test_purl_components_cannot_change_the_structure() {
    let purl = Purl {
        package_type: "npm".into(),
        namespace: Some("a@b/c?d".into()),
        name: "foo/bar@1.0.0".into(),
        version: Some("1.0.0+build/x".into()),
        qualifiers: Some("a=b#c".into()),
        subpath: Some("dir with space/file".into()),
    };
    assert_eq!(
        purl.to_purl(),
        "pkg:npm/a%40b/c%3Fd/foo%2Fbar%401.0.0@1.0.0+build%2Fx?a=b%23c#dir%20with%20space/file"
    );
    let parsed = Purl::parse(&purl.to_purl()).unwrap();
    assert_eq!(parsed.name, "foo%2Fbar%401.0.0");
    assert_eq!(parsed.version.as_deref(), Some("1.0.0+build%2Fx"));
    assert_eq!(parsed.qualifiers.as_deref(), Some("a=b%23c"));
}

#[test]
fn test_purl_subpath_encodes_the_fragment_separator() {
    let purl = Purl {
        package_type: "npm".into(),
        namespace: None,
        name: "name".into(),
        version: None,
        qualifiers: None,
        subpath: Some("docs/index#section".into()),
    };
    assert_eq!(purl.to_purl(), "pkg:npm/name#docs/index%23section");
    let parsed = Purl::parse(&purl.to_purl()).unwrap();
    assert_eq!(parsed.subpath.as_deref(), Some("docs/index%23section"));
}

#[test]
fn test_purl_keeps_version_and_name_characters_literal() {
    let purl = Purl {
        package_type: "deb".into(),
        namespace: Some("debian".into()),
        name: "libstdc++6".into(),
        version: Some("1:12.2.0-3+build1".into()),
        qualifiers: Some("arch=i386&distro=jessie".into()),
        subpath: None,
    };
    assert_eq!(
        purl.to_purl(),
        "pkg:deb/debian/libstdc++6@1:12.2.0-3+build1?arch=i386&distro=jessie"
    );
}

#[test]
fn test_purl_type_must_be_a_type() {
    assert!(validate_purl_type("npm").is_ok());
    assert!(validate_purl_type("github").is_ok());
    assert!(validate_purl_type("oci").is_ok());
    for invalid in ["", "npm/x", "npm?y", "npm#z", "1npm", "np m", "npm@x"] {
        assert!(validate_purl_type(invalid).is_err(), "{invalid:?}");
    }
}

#[test]
fn test_purl_types_that_reuse_another_order() {
    // Registered PURL types that anyver serves with one of its own modes.
    let types = [
        ("hackage", Ecosystem::Hackage),
        ("alpm", Ecosystem::Arch),
        ("opam", Ecosystem::Debian),
        ("vscode-extension", Ecosystem::Semver),
        ("cocoapods", Ecosystem::Generic),
        ("otp", Ecosystem::Generic),
    ];
    for (package_type, ecosystem) in types {
        let purl = Purl::parse(&format!("pkg:{package_type}/name@1.2.3")).unwrap();
        assert_eq!(purl.ecosystem(), Some(ecosystem), "{package_type}");
    }
    // Types with commit-based versions have no order to offer.
    for package_type in ["git", "github", "huggingface"] {
        let purl = Purl::parse(&format!("pkg:{package_type}/owner/name@1.2.3")).unwrap();
        assert_eq!(purl.ecosystem(), None, "{package_type}");
    }
}

#[test]
fn test_hackage_purl_and_vers_name_the_same_mode() {
    // `vers:hackage/` was already accepted; the purl must resolve to it too.
    let vers = Vers::parse("vers:hackage/>=2.2").unwrap();
    let purl = Purl::parse("pkg:hackage/mtl@2.2.2").unwrap();
    assert_eq!(purl.ecosystem(), Some(vers.ecosystem));
}

// ====================================================================
// VERS scheme names
// ====================================================================

#[test]
fn test_vers_alpine_uses_the_purl_type() {
    // Alpine's registered PURL type is `apk`; `alpine` is an accepted alias.
    let vers = Vers::new(Ecosystem::Alpine, ">=1.0.0-r1").unwrap();
    assert_eq!(vers.to_vers(), "vers:apk/>=1.0.0-r1");
    assert!(Vers::parse("vers:apk/>=1.0.0-r1").is_ok());
    assert!(Vers::parse("vers:alpine/>=1.0.0-r1").is_ok());
}
