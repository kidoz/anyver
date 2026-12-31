"""Generated cases and regressions for compiled ranges and advisory matching."""

from itertools import permutations, product

import pytest

import anyver
from anyver import Version, VersionRange


@pytest.mark.parametrize("branch", ["15", "16-qpr2", "12L", "Kernel"])
def test_android_branch_forms_match_the_same_kernel_windows(branch):
    record = {
        "package": {"ecosystem": "Android"},
        "ranges": [{"events": [{"introduced": ":0"}, {"fixed": ":2026-08-05"}]}],
    }
    start = Version(branch, "android")
    zero = Version(f"{branch}:0", "android")
    assert start == zero
    assert start.segments() == zero.segments()
    assert start.epoch == zero.epoch == 0
    assert anyver.osv_affected(branch, record)
    assert anyver.osv_affected(zero.raw, record)
    assert not anyver.osv_affected(f"{branch}:2026-08-05", record)


def test_android_metadata_and_open_branch():
    v = Version("15:2026-06-01", "android")
    assert v.epoch == 0
    assert v.major == 15
    assert v.segments() == (15, 2026, 6, 1)
    assert v.to_dict()["epoch"] == 0
    record = {"ranges": [{"events": [{"introduced": "15:0"}]}]}
    assert anyver.osv_affected(v.raw, record, "android")
    assert not anyver.osv_affected("16:0", record, "android")


@pytest.mark.parametrize("name", ["Bitnami", "Root:Bitnami"])
def test_bitnami_matches_original_tag_and_application(name):
    tag = "6.4.3-debian-12-r10"
    record = {"package": {"ecosystem": name}, "versions": [tag]}
    assert anyver.osv_affected(tag, record)
    assert not anyver.osv_affected("6.4.3-debian-12-r11", record)
    record["versions"] = ["6.4.3"]
    assert anyver.osv_affected(tag, record)
    record["versions"] = []
    record["ranges"] = [{"type": "SEMVER", "events": [{"introduced": "0"}, {"fixed": "6.4.3"}]}]
    assert not anyver.osv_affected(tag, record)


def test_exact_osv_match_does_not_require_range_comparator():
    record = {
        "package": {"ecosystem": "OSS-Fuzz"},
        "ranges": [{"events": [{"introduced": "0"}]}],
        "versions": ["main"],
    }
    assert anyver.osv_affected("main", record)
    with pytest.raises(ValueError):
        anyver.osv_affected("other", record)


def test_osv_resource_limits():
    assert anyver.osv_ecosystem("Root:" * 16 + "Debian:12") == "debian"
    with pytest.raises(ValueError, match="layers"):
        anyver.osv_ecosystem("Root:" * 17 + "Debian:12")
    for record in [
        {"versions": ["1"] * 65537},
        {"ranges": [{"events": [{"introduced": "0"}] * 65536}]},
        {"versions": ["x" * 4097]},
        {"versions": ["x" * 4096] * 1025},
    ]:
        with pytest.raises(ValueError, match="exceeds"):
            anyver.osv_affected("1", record)


def test_many_windows_and_limits_preserve_gaps():
    events = []
    for i in reversed(range(1000)):
        events.extend([{"fixed": f"{i}.2.0"}, {"introduced": f"{i}.1.0"}, {"limit": f"{i}.0.0"}])
    record = {"ranges": [{"type": "SEMVER", "events": events}]}
    assert anyver.osv_affected("998.1.0", record)
    assert not anyver.osv_affected("998.2.0", record)
    assert not anyver.osv_affected("999.1.0", record)


@pytest.mark.parametrize(
    "eco,values",
    [
        ("maven", ["1-foo.sp-0", "1-foo-alpha", "1-foo"]),
        ("arch", ["1.0-1", "1.0", "1.0-0"]),
        ("ruby", ["1.a", "1.0.a", "1.b"]),
    ],
)
def test_vers_is_permutation_invariant_for_non_total_native_orders(eco, values):
    constraints = [">=" + values[0], "<" + values[1], ">=" + values[2]]
    for target in [*values, "0", "2"]:
        results = {
            anyver.vers_contains(f"vers:{eco}/" + "|".join(order), target)
            for order in permutations(constraints)
        }
        assert len(results) == 1


@pytest.mark.parametrize("eco", ["semver", "crates", "swift", "hex", "dart", "helm", "julia", "go"])
def test_semver_domain_has_discrete_gaps(eco):
    prefix = "v" if eco == "go" else ""
    first = prefix + "0.0.0-0"
    assert not anyver.ranges_intersect("<" + first, "*", eco)
    for pre in ["0", "alpha", "alpha.1", "rc.18446744073709551616"]:
        v = f"{prefix}1.0.0-{pre}"
        assert not anyver.ranges_intersect(">" + v, "<" + v + ".0", eco)
        assert anyver.ranges_intersect(">" + v, "<=" + v + ".0", eco)
        assert not anyver.ranges_intersect(f">{v},!={v}.0", f"<{v}.0.0", eco)
    assert anyver.ranges_intersect(f">{prefix}1.0.0", f"<{prefix}1.0.1", eco)


@pytest.mark.parametrize("bad", ["==bad", ">=broken", "!=bad", "==1.*.invalid", "^1.x.2"])
def test_every_bound_is_validated_before_matching(bad):
    for spec in (f"* || {bad}", f"{bad} || *", f"<0.0.0,{bad}"):
        with pytest.raises(ValueError):
            VersionRange(spec, "semver")
        with pytest.raises(ValueError):
            anyver.satisfies("1.0.0", spec, "semver")
        with pytest.raises(ValueError):
            anyver.ranges_intersect("*", spec, "semver")


@pytest.mark.parametrize("eco,raw", [("jdk", "17-1"), ("nuget", "1.2.3-1"), ("android", "15:0")])
def test_generic_conversion_uses_raw_text(eco, raw):
    value = Version(raw, eco)
    assert value.compare(raw, "generic") == anyver.compare(value, raw) == 0
    assert anyver.batch_compare([(raw, value), (value, raw)]) == [0, 0]
    assert anyver.min_version([raw, value]) is raw
    assert anyver.max_version([raw, value]) is value


def test_compiled_ranges_are_reusable_and_scoped():
    selected = VersionRange(">=1.0,<2.0 || ==3.0", "pypi")
    assert selected.ecosystem == "pep440"
    assert selected.intersects(VersionRange("==3.0", "pep440"))
    assert not selected.intersects(VersionRange("==2.0", "python"))
    with pytest.raises(ValueError):
        selected.intersects(VersionRange("*", "npm"))
    with pytest.raises(ValueError):
        selected.contains("bad")
    assert "1.0" in selected


def test_generated_total_order_and_hash_laws():
    for eco in ["semver", "pep440", "generic", "bitnami", "debian", "rpm"]:
        values = [
            Version(f"{major}.{minor}.0{suffix}", eco)
            for major, minor, suffix in product(range(3), range(2), ["", "-rc.1", "+local"])
        ]
        for a, b in product(values, repeat=2):
            assert a.compare(b) == -b.compare(a)
            assert (a < b) == (a.sort_key() < b.sort_key())
            if a == b:
                assert hash(a) == hash(b)
        for a, b, c in product(values, repeat=3):
            if a <= b <= c:
                assert a <= c


def test_generated_intersections_against_finite_enumeration():
    # Adjacent prerelease successors make the enumerated domain exhaustive.
    versions = ["1.0.0-alpha" + ".0" * i for i in range(5)]
    domain = f">={versions[0]},<={versions[-1]}"
    specs = [f"{domain},{op}{v}" for op, v in product(["<", "<=", ">", ">=", "!=", "=="], versions)]
    for eco in ["npm", "semver"]:
        compiled = [VersionRange(spec, eco) for spec in specs]
        for spec, selected in zip(specs, compiled, strict=True):
            for value in versions:
                assert (value in selected) == anyver.range_contains(value, spec, eco)
        for left, right in product(compiled, repeat=2):
            assert left.intersects(right) == any(v in left and v in right for v in versions)


@pytest.mark.parametrize(
    "ecosystem,target,bounds",
    [
        ("maven", "1-foo", [">1-foo.sp-0", ">1-foo-alpha"]),
        ("arch", "1.0-1", [">1.0", ">1.0-0"]),
        ("ruby", "1.b", [">1.a", ">1.0.a"]),
    ],
)
def test_compiled_conjunction_keeps_native_comparisons(ecosystem, target, bounds):
    expected = all(anyver.satisfies(target, bound, ecosystem) for bound in bounds)
    for order in permutations(bounds):
        selected = VersionRange(",".join(order), ecosystem)
        assert selected.contains(target) == expected
        exact = VersionRange("==" + target, ecosystem)
        # Ruby's canonical equality spans spellings on different sides of
        # the same bound. The literal target alone cannot prove disjointness.
        if ecosystem == "ruby":
            assert "1.0.b" in exact and "1.0.b" in selected
            assert selected.intersects(exact)
        else:
            assert selected.intersects(exact) == expected


@pytest.mark.parametrize(
    "events,expected",
    [
        ([{"introduced": "1.0.0"}, {"last_affected": "1.0.0"}], [False, True, False, False]),
        ([{"introduced": "1.0.0"}, {"fixed": "1.0.0+build"}], [False] * 4),
        (
            [{"introduced": "0"}, {"fixed": "1.0.0"}, {"introduced": "1.0.0"}, {"fixed": "2.0.0"}],
            [True, True, True, False],
        ),
        (
            [{"introduced": "1.0.0"}, {"introduced": "1.0.0"}, {"fixed": "2.0.0"}],
            [False, True, True, False],
        ),
    ],
)
def test_osv_coincident_events_are_order_independent(events, expected):
    for order in permutations(events):
        record = {"ranges": [{"type": "SEMVER", "events": list(order)}]}
        assert [
            anyver.osv_affected(v, record) for v in ("0.9.0", "1.0.0", "1.5.0", "2.0.0")
        ] == expected


@pytest.mark.parametrize(
    "target,clauses",
    [
        ("1.0-2", [">=1.0", ">1.0-1"]),
        ("1.0-1", ["<=1.0", "<1.0-2"]),
        ("1.0", ["==1.0-1", "==1.0-2"]),
    ],
)
def test_arch_conjunctions_keep_native_witnesses(target, clauses):
    for a, b in permutations(clauses):
        left, right = VersionRange(a, "arch"), VersionRange(b, "arch")
        assert target in left and target in right
        assert target in VersionRange(f"{a},{b}", "arch")
        assert left.intersects(right)


@pytest.mark.parametrize(
    "eco,lower,upper,expected",
    [
        ("pep440", "*", "<0.dev0", False),
        ("pep440", "*", "<=0.dev0", True),
        ("pep440", "!=0.dev0", "<=0.dev0", False),
        ("nuget", ">1-alpha", "<1-alpha.0", False),
        ("nuget", ">1-alpha,!=1-ALPHA.0", "<1-alpha.0.0", False),
        ("nuget", ">1.0", "<1.0.0.1-0", False),
        ("nuget", ">1.0", "<=1.0.0.1-0", True),
        ("nuget", ">2147483647.2147483647.2147483647.2147483647", "*", False),
        ("bitnami", ">6.4.3-debian-12-r10", "<6.4.3-debian-12-r11", False),
        ("bitnami", ">1-r2,!=1-r3", "<1-r4", False),
        ("bitnami", ">1-r2,!=1-r3", "<=1-r4", True),
        ("jdk", "*", "<1-0", False),
        ("jdk", ">21+1", "<21+1--", False),
        ("arch", "==1.0-1,!=1.0", "==1.0-2", False),
        ("arch", "==1.0", ">1.0-1", True),
        ("arch", ">1.0", "<1.0-2", False),
    ],
)
def test_intersections_respect_version_domain(eco, lower, upper, expected):
    for a, b in permutations((lower, upper)):
        assert anyver.ranges_intersect(a, b, eco) is expected
        assert VersionRange(a, eco).intersects(VersionRange(b, eco)) is expected


@pytest.mark.parametrize("spec", ["[>=1.0,2.0)", "[1.0,<<2.0)", "[1.0,<=2.0)", "[1.0,2.0=3)"])
def test_interval_bounds_reject_operators(spec):
    for value in (spec, "* || " + spec):
        with pytest.raises(ValueError):
            VersionRange(value)
        with pytest.raises(ValueError):
            anyver.satisfies("1.5", value)


@pytest.mark.parametrize(
    "eco,versions",
    [
        ("maven", ["0", "1", "1-foo.sp-0", "1-foo-alpha", "1-foo", "1-rc", "1-1", "2"]),
        ("arch", ["1", "1-1", "1-1.1", "1-2", "1.0", "1.0-1", "2"]),
        ("ruby", ["1", "1.a", "1.0.a", "1.b", "1.0.b", "1.0.0.b", "2"]),
    ],
)
def test_native_intersection_preserves_known_witnesses(eco, versions):
    ranges = [
        VersionRange(op + version, eco)
        for op, version in product(["<", "<=", ">", ">=", "!=", "=="], versions)
    ]
    accepted = [{v for v in versions if v in r} for r in ranges]
    for i, j in product(range(len(ranges)), repeat=2):
        if accepted[i] & accepted[j]:
            assert ranges[i].intersects(ranges[j])


@pytest.mark.parametrize("eco", ["maven", "arch", "ruby"])
def test_disjoint_native_ranges(eco):
    assert not anyver.ranges_intersect(">2", "<1", eco)
    assert not anyver.ranges_intersect("<1", ">=1", eco)
    assert not anyver.ranges_intersect("==1", "!=1", eco)


@pytest.mark.parametrize(
    "eco,versions",
    [
        ("nuget", ["1-rc" + ".0" * i for i in range(5)]),
        ("bitnami", [f"6.4.3-debian-12-r{i}" for i in range(5)]),
        ("jdk", ["21+3"] + ["21+3-" + "-" * i for i in range(1, 5)]),
        ("alpine", ["1"] + [f"1-r{i}" for i in range(4)]),
        ("homebrew", [f"1_{i}" for i in range(5)]),
    ],
)
def test_discrete_intersections_by_enumeration(eco, versions):
    domain = f">={versions[0]},<={versions[-1]}"
    specs = [f"{domain},{op}{v}" for op, v in product(["<", "<=", ">", ">=", "!=", "=="], versions)]
    ranges = [VersionRange(spec, eco) for spec in specs]
    for left, right in product(ranges, repeat=2):
        assert left.intersects(right) == any(v in left and v in right for v in versions)
