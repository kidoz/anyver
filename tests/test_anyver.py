"""Comprehensive test suite for anyver library."""

from itertools import product

import pytest

import anyver
from anyver import Version

# ============================================================================
# Version object: construction, str, repr
# ============================================================================


class TestVersionConstruction:
    def test_str(self):
        v = Version("1.2.3-alpha.1+build.42")
        assert str(v) == "1.2.3-alpha.1+build.42"

    def test_repr(self):
        v = Version("1.2.3-alpha.1+build.42")
        assert repr(v) == "Version('1.2.3-alpha.1+build.42')"

    def test_version_shortcut(self):
        v = anyver.version("2.0.0")
        assert str(v) == "2.0.0"

    def test_empty_string(self):
        v = Version("")
        assert str(v) == ""
        assert not bool(v)

    def test_non_string_raises_typeerror(self):
        with pytest.raises(TypeError):
            Version(123)


# ============================================================================
# Properties
# ============================================================================


class TestProperties:
    def test_epoch_default(self):
        assert Version("1.2.3").epoch == 0

    def test_epoch_pep440(self):
        assert Version("1!2.3.4.post1+local").epoch == 1

    def test_epoch_debian(self):
        assert Version("1:2.3-1").epoch == 1

    def test_build(self):
        assert Version("1.2.3-alpha.1+build.42").build == "build.42"

    def test_build_local(self):
        assert Version("1!2.3.4.post1+local").build == "local"

    def test_build_empty(self):
        assert Version("1.0").build == ""

    def test_is_prerelease_true(self):
        assert Version("1.2.3-alpha.1+build.42").is_prerelease is True

    def test_is_prerelease_false(self):
        assert Version("1!2.3.4.post1+local").is_prerelease is False

    def test_is_postrelease_true(self):
        assert Version("1!2.3.4.post1+local").is_postrelease is True

    def test_is_postrelease_false(self):
        assert Version("1.2.3-alpha.1+build.42").is_postrelease is False

    def test_is_postrelease_caret(self):
        assert Version("1.0^git1").is_postrelease is True

    def test_major(self):
        assert Version("3.14.159").major == 3

    def test_minor(self):
        assert Version("3.14.159").minor == 14

    def test_patch(self):
        assert Version("3.14.159").patch == 159

    def test_count(self):
        assert Version("3.14.159").count == 3

    def test_major_missing(self):
        v = Version("1")
        assert v.major == 1
        assert v.minor == 0
        assert v.patch == 0


# ============================================================================
# Segments and release
# ============================================================================


class TestSegments:
    def test_segments_tuple(self):
        v = Version("1.2.3-alpha.1+build.42")
        assert v.segments() == (1, 2, 3, "alpha", 1)

    def test_segments_type(self):
        assert isinstance(Version("1.0").segments(), tuple)

    def test_release_tuple(self):
        v = Version("1.2.3-alpha.1+build.42")
        assert v.release() == (1, 2, 3)

    def test_pep440_segments(self):
        assert Version("5.0a1").segments() == (5, 0, "a", 1)
        assert Version("5.0a1").release() == (5, 0)

    def test_semver_rc_segments(self):
        assert Version("1.2.3-rc1").segments() == (1, 2, 3, "rc", 1)
        assert Version("1.2.3-rc1").release() == (1, 2, 3)


# ============================================================================
# Indexing
# ============================================================================


class TestIndexing:
    def test_numeric_index(self):
        v = Version("10.20.30")
        assert v[0] == 10
        assert v[1] == 20
        assert v[2] == 30

    def test_negative_index(self):
        v = Version("10.20.30")
        assert v[-1] == 30

    def test_text_index(self):
        v = Version("1.0.0-beta.3")
        assert v[3] == "beta"
        assert v[4] == 3

    def test_out_of_range(self):
        v = Version("1.0.0-beta.3")
        with pytest.raises(IndexError):
            _ = v[100]


# ============================================================================
# Sequence protocol: len, bool
# ============================================================================


class TestSequence:
    def test_len_3(self):
        assert len(Version("1.2.3")) == 3

    def test_len_5(self):
        assert len(Version("1.2.3-rc.1")) == 5

    def test_bool_true(self):
        assert bool(Version("1.0"))

    def test_bool_empty(self):
        assert not bool(Version(""))


# ============================================================================
# Hash, set, dict
# ============================================================================


class TestHash:
    def test_set_dedup(self):
        s = {Version("1.0"), Version("1.0.0"), Version("2.0")}
        assert len(s) == 2

    def test_dict_lookup(self):
        d = {Version("1.0"): "one"}
        assert d[Version("1.0.0")] == "one"


# ============================================================================
# Comparison operators
# ============================================================================


class TestOperators:
    def test_lt(self):
        assert Version("1.0") < Version("2.0")

    def test_le(self):
        assert Version("1.0") <= Version("1.0.0")

    def test_eq(self):
        assert Version("1.0") == Version("1.0.0")

    def test_ne(self):
        assert Version("1.0") != Version("2.0")

    def test_gt(self):
        assert Version("2.0") > Version("1.0")

    def test_ge(self):
        assert Version("2.0") >= Version("1.0")

    def test_eq_vprefix(self):
        assert Version("v1.0") == Version("1.0")

    def test_eq_build(self):
        assert Version("1.0+a") == Version("1.0+b")

    def test_eq_epoch_zero(self):
        assert Version("0:1.0") == Version("1.0")


# ============================================================================
# Version.compare() method
# ============================================================================


class TestVersionCompare:
    def test_compare_str_lt(self):
        assert Version("1.5.0").compare("2.0.0") == -1

    def test_compare_str_gt(self):
        assert Version("1.5.0").compare("1.0.0") == 1

    def test_compare_str_eq(self):
        assert Version("1.5.0").compare("1.5.0") == 0

    def test_compare_version_obj(self):
        assert Version("1.5.0").compare(Version("2.0")) == -1


# ============================================================================
# Module-level compare() with mixed types
# ============================================================================


class TestModuleCompare:
    def test_str_str(self):
        assert anyver.compare("1.0", "2.0") == -1

    def test_ver_ver(self):
        assert anyver.compare(Version("1.0"), Version("2.0")) == -1

    def test_ver_str(self):
        assert anyver.compare(Version("1.0"), "2.0") == -1

    def test_str_ver(self):
        assert anyver.compare("1.0", Version("2.0")) == -1


# ============================================================================
# Basic numeric comparisons
# ============================================================================


class TestBasicNumeric:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1", "2", -1),
            ("2", "1", 1),
            ("1", "1", 0),
            ("1.0", "1.0.0", 0),
            ("1.0.0", "1.0.1", -1),
            ("1.0.1", "1.1.0", -1),
            ("1.1.0", "2.0.0", -1),
            ("10.0.0", "9.0.0", 1),
            ("1.2.3", "1.2.3", 0),
            ("0.0.1", "0.0.2", -1),
            ("1.2", "1.10", -1),
            ("1.0.0.0.0", "1.0.0", 0),
            ("0", "0.0.0", 0),
        ],
    )
    def test_basic(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# v-prefix
# ============================================================================


class TestVPrefix:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("v1.0.0", "1.0.0", 0),
            ("V1.0.0", "1.0.0", 0),
            ("v2.0.0", "v1.0.0", 1),
            ("v0.1.0", "v0.2.0", -1),
        ],
    )
    def test_vprefix(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# SemVer pre-release
# ============================================================================


class TestSemVerPrerelease:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0.0-alpha", "1.0.0-alpha.1", -1),
            ("1.0.0-alpha", "1.0.0-beta", -1),
            ("1.0.0-beta", "1.0.0-rc", -1),
            ("1.0.0-rc", "1.0.0", -1),
            ("1.0.0-alpha", "1.0.0", -1),
            ("1.0.0+build", "1.0.0", 0),
            ("1.0.0+build.1", "1.0.0+build.2", 0),
            ("1.0.0+20130313144700", "1.0.0", 0),
        ],
    )
    def test_semver(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# SemVer strict
# ============================================================================


class TestSemVerStrict:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0.0-alpha", "1.0.0-alpha.1", -1),
            ("1.0.0-alpha.1", "1.0.0-alpha.beta", -1),
            ("1.0.0-beta.2", "1.0.0-beta.11", -1),
            ("1.0.0-rc.1", "1.0.0", -1),
            ("1.0.0+build", "1.0.0", 0),
            ("0.0.0", "0.0.1", -1),
        ],
    )
    def test_strict(self, a, b, expected):
        assert anyver.compare_semver_strict(a, b) == expected

    def test_invalid_raises(self):
        with pytest.raises(ValueError):
            anyver.compare_semver_strict("1.0", "2.0")


# ============================================================================
# Ecosystem dispatch
# ============================================================================


class TestEcosystemDispatch:
    def test_compare_default_generic(self):
        # Generic parser keeps Num > Text rule in prerelease segments
        assert anyver.compare("1.0.0-alpha.1", "1.0.0-alpha.beta") == 1

    def test_compare_semver_ecosystem(self):
        # Strict SemVer: numeric prerelease identifiers sort before alpha
        assert (
            anyver.compare(
                "1.0.0-alpha.1",
                "1.0.0-alpha.beta",
                ecosystem="semver",
            )
            == -1
        )

    def test_version_compare_semver_ecosystem(self):
        v = Version("1.0.0-alpha.1")
        assert v.compare("1.0.0-alpha.beta", ecosystem="semver") == -1

    def test_module_compare_version_inputs_semver_ecosystem(self):
        assert (
            anyver.compare(
                Version("1.0.0-alpha.1"),
                Version("1.0.0-alpha.beta"),
                ecosystem="semver",
            )
            == -1
        )

    def test_sort_semver_ecosystem(self):
        values = ["1.0.0-alpha.beta", "1.0.0-alpha.1", "1.0.0"]
        assert anyver.sort_versions(values, ecosystem="semver") == [
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0",
        ]

    def test_batch_compare_semver_ecosystem(self):
        pairs = [("1.0.0-alpha.1", "1.0.0-alpha.beta")]
        assert anyver.batch_compare(pairs, ecosystem="semver") == [-1]

    def test_bool_helpers_semver_ecosystem(self):
        assert anyver.lt("1.0.0-alpha.1", "1.0.0-alpha.beta", ecosystem="semver") is True
        assert anyver.gte("1.0.0", "1.0.0", ecosystem="semver") is True
        assert anyver.lte("1.0.0-alpha.1", "1.0.0", ecosystem="semver") is True

    def test_invalid_ecosystem_raises(self):
        with pytest.raises(ValueError):
            anyver.compare("1.0", "2.0", ecosystem="unknown")

    def test_invalid_semver_in_semver_ecosystem_raises(self):
        with pytest.raises(ValueError):
            anyver.compare("1.0", "2.0.0", ecosystem="semver")


# ============================================================================
# PEP 440
# ============================================================================


class TestPEP440:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0a1", "1.0a2", -1),
            ("1.0a2", "1.0b1", -1),
            ("1.0b1", "1.0rc1", -1),
            ("1.0rc1", "1.0", -1),
            ("1.0.dev1", "1.0a1", -1),
            ("1.0.dev1", "1.0", -1),
            ("1.0", "1.0.post1", -1),
            ("1.0.post1", "1.0.post2", -1),
            ("1!0.1", "2.0", 1),
        ],
    )
    def test_pep440(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# Debian/dpkg
# ============================================================================


class TestDebian:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0~alpha", "1.0~beta", -1),
            ("1.0~rc1", "1.0", -1),
            ("1.0~alpha", "1.0", -1),
            ("1:0.1", "2.0", 1),
            ("2:1.0", "1:2.0", 1),
            ("0:1.0", "1.0", 0),
            ("1.0+deb9u1", "1.0+deb9u2", 0),
        ],
    )
    def test_debian(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# RPM
# ============================================================================


class TestRPM:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0~rc1", "1.0", -1),
            ("1.0", "1.0^git1", -1),
            ("1.0-1^git1", "1.0-1.fc33", -1),
            # Native RPM tests for caret
            ("1.0^", "1.0", 1),
            ("1.0", "1.0^", -1),
            ("1.0^git1", "1.0", 1),
            ("1.0^git1", "1.0^git2", -1),
            ("1.0^git1", "1.01", -1),
            ("1.0^20160101", "1.0.1", -1),
            ("1.0~rc1^git1", "1.0~rc1", 1),
            ("1.0^git1~pre", "1.0^git1", -1),
        ],
    )
    def test_rpm(self, a, b, expected):
        assert anyver.compare(a, b, ecosystem="rpm") == expected


# ============================================================================
# Go modules
# ============================================================================


class TestGoModules:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("v1.0.0", "v1.0.1", -1),
            ("v1.0.0-alpha", "v1.0.0", -1),
            ("v2.0.0+incompatible", "v2.0.0", 0),
            ("v2.0.0+incompatible", "v2.0.1+incompatible", -1),
        ],
    )
    def test_go(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# Ruby Gems
# ============================================================================


class TestRubyGems:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0.0.pre", "1.0.0", -1),
            ("1.0.0.alpha", "1.0.0.beta", -1),
            ("1.0.0.beta", "1.0.0.rc1", -1),
            ("1.0.0.rc1", "1.0.0", -1),
            ("3.2", "3.10", -1),
        ],
    )
    def test_ruby(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# Maven
# ============================================================================


class TestMaven:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0-alpha-1", "1.0-beta-1", -1),
            ("1.0-beta-1", "1.0-rc-1", -1),
            ("1.0-SNAPSHOT", "1.0", -1),
            ("1.0", "1.0-sp-1", -1),
        ],
    )
    def test_maven(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# Real-world packages
# ============================================================================


class TestRealWorld:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("4.2", "5.0a1", -1),
            ("5.0a1", "5.0b1", -1),
            ("5.0b1", "5.0rc1", -1),
            ("5.0rc1", "5.0", -1),
            ("7.1.0.beta1", "7.1.0.rc1", -1),
            ("7.1.0.rc1", "7.1.0", -1),
            ("18.17.0", "20.0.0", -1),
            ("5.15.0", "6.1.0", -1),
            ("5.3.30", "6.0.0", -1),
            ("2.31.0", "2.32.0", -1),
        ],
    )
    def test_real_world(self, a, b, expected):
        assert anyver.compare(a, b) == expected


# ============================================================================
# sort_versions
# ============================================================================


class TestSortVersions:
    def test_basic_sort(self):
        assert anyver.sort_versions(["2.0", "1.0-alpha", "1.0", "0.1"]) == [
            "0.1",
            "1.0-alpha",
            "1.0",
            "2.0",
        ]

    def test_full_sort(self):
        versions = [
            "2.0.0",
            "1.0.0-alpha",
            "1.0.0",
            "0.1.0",
            "1.0.0-rc.1",
            "1.0.0-beta",
            "3.0.0",
            "0.0.1",
        ]
        expected = [
            "0.0.1",
            "0.1.0",
            "1.0.0-alpha",
            "1.0.0-beta",
            "1.0.0-rc.1",
            "1.0.0",
            "2.0.0",
            "3.0.0",
        ]
        assert anyver.sort_versions(versions) == expected


# ============================================================================
# batch_compare
# ============================================================================


class TestBatchCompare:
    def test_batch(self):
        assert anyver.batch_compare([("1.0", "2.0"), ("2.0", "1.0"), ("1.0", "1.0")]) == [-1, 1, 0]


# ============================================================================
# min_version / max_version
# ============================================================================


class TestMinMax:
    def test_max(self):
        assert anyver.max_version(["1.0", "3.0", "2.0"]) == "3.0"

    def test_min(self):
        assert anyver.min_version(["1.0", "3.0", "2.0"]) == "1.0"

    def test_max_empty(self):
        with pytest.raises(ValueError):
            anyver.max_version([])

    def test_min_empty(self):
        with pytest.raises(ValueError):
            anyver.min_version([])


# ============================================================================
# Boolean helpers
# ============================================================================


class TestBooleanHelpers:
    def test_gt(self):
        assert anyver.gt("2.0", "1.0") is True

    def test_ge(self):
        assert anyver.ge("1.0", "1.0.0") is True

    def test_lt(self):
        assert anyver.lt("1.0", "2.0") is True

    def test_le(self):
        assert anyver.le("1.0", "1.0.0") is True

    def test_eq(self):
        assert anyver.eq("1.0", "1.0.0") is True

    def test_ne(self):
        assert anyver.ne("1.0", "2.0") is True


# ============================================================================
# to_dict
# ============================================================================


class TestToDict:
    def test_basic(self):
        v = Version("1.2.3-rc.1+build.42")
        d = v.to_dict()
        assert d == {
            "raw": "1.2.3-rc.1+build.42",
            "ecosystem": v.ecosystem,
            "epoch": 0,
            "major": 1,
            "minor": 2,
            "patch": 3,
            "build": "build.42",
            "is_prerelease": True,
            "is_postrelease": False,
        }

    def test_from_dict_roundtrip(self):
        for raw, eco in [
            ("1.2.3", "auto"),
            ("1!2.3.4.post1+local", "pep440"),
            ("v2.0.0+incompatible", "go"),
            ("1.0~rc1", "debian"),
        ]:
            v = Version(raw, ecosystem=eco)
            v2 = Version.from_dict(v.to_dict())
            assert v == v2
            assert v.ecosystem == v2.ecosystem
            assert v.raw == v2.raw


# ============================================================================
# sort_key
# ============================================================================


class TestSortKey:
    def test_basic(self):
        v = Version("1.2.3-rc.1+build.42")
        sk = v.sort_key()
        assert sk == (
            (2, 0, ""),  # epoch
            (100, 1, ""),
            (100, 2, ""),
            (100, 3, ""),
            (20, 0, ""),  # canonical rc weight
            (100, 1, ""),
            (30, 0, ""),  # release sentinel
        )

    def test_isomorphism_simple(self):
        """sort_key ordering matches compare for versions without trailing-zero ambiguity."""
        versions = ["0.0.1", "0.1.0", "1.0.0", "1.0.1", "2.0.0", "3.0.0", "10.0.0"]
        sorted_by_key = sorted(versions, key=lambda v: Version(v).sort_key())
        for i in range(len(sorted_by_key) - 1):
            a, b = sorted_by_key[i], sorted_by_key[i + 1]
            assert anyver.compare(a, b) <= 0, f"{a} should be <= {b}"

    def test_isomorphism_pep440(self):
        """sort_key ordering matches compare for PEP 440 dev/post versions."""
        versions = ["1.0.dev1", "1.0a1", "1.0b1", "1.0rc1", "1.0", "1.0.post1"]
        sorted_by_key = sorted(versions, key=lambda v: Version(v, ecosystem="pep440").sort_key())
        for i in range(len(sorted_by_key) - 1):
            a, b = sorted_by_key[i], sorted_by_key[i + 1]
            assert anyver.compare(a, b, ecosystem="pep440") < 0, f"{a} should be < {b}"

    def test_isomorphism_prerelease(self):
        """sort_key ordering matches compare for pre-release vs release."""
        versions = ["1.0.0-alpha", "1.0.0-beta", "1.0.0-rc", "1.0.0", "1.0.0-post"]
        sorted_by_key = sorted(versions, key=lambda v: Version(v).sort_key())
        for i in range(len(sorted_by_key) - 1):
            a, b = sorted_by_key[i], sorted_by_key[i + 1]
            assert anyver.compare(a, b) < 0, f"{a} should be < {b}"

    def test_sort_key_structure(self):
        """sort_key returns well-formed tuple of 3-element tuples."""
        sk = Version("1.0.0-alpha").sort_key()
        assert isinstance(sk, tuple)
        for item in sk:
            assert isinstance(item, tuple)
            assert len(item) == 3

    def test_equal_versions_same_key(self):
        """Equal versions must produce equal sort keys."""
        assert Version("1.0").sort_key() == Version("1.0.0").sort_key()
        assert Version("v1.0.0").sort_key() == Version("1.0.0").sort_key()

    def test_pep440_local_label_key_ordered(self):
        """A PEP 440 local label sorts strictly above the bare release, and the
        sort key reflects it (regression: previously both keys were equal)."""
        base = Version("1.0", ecosystem="pep440")
        local = Version("1.0+abc", ecosystem="pep440")
        assert local.compare(base) == 1
        assert local.sort_key() != base.sort_key()
        assert local.sort_key() > base.sort_key()

    def test_isomorphism_pep440_local(self):
        """sort_key stays isomorphic with compare() once local labels matter."""
        versions = ["1.0", "1.0+abc", "1.0+abd", "1.0+1", "1.0.post1"]
        keyed = sorted(versions, key=lambda s: Version(s, ecosystem="pep440").sort_key())
        for i in range(len(keyed) - 1):
            a = Version(keyed[i], ecosystem="pep440")
            b = Version(keyed[i + 1], ecosystem="pep440")
            assert a.compare(b) <= 0, f"{keyed[i]} should be <= {keyed[i + 1]}"


# ============================================================================
# Transitivity
# ============================================================================


class TestTransitivity:
    def test_trailing_zero_post_release(self):
        """1.0 == 1.0.0 and 1.0 < 1.0.post1 implies 1.0.0 < 1.0.post1"""
        assert anyver.compare("1.0", "1.0.0") == 0
        assert anyver.compare("1.0", "1.0.post1") == -1
        assert anyver.compare("1.0.0", "1.0.post1") == -1

    def test_trailing_zero_prerelease(self):
        """1.0 == 1.0.0 and 1.0.alpha < 1.0 implies 1.0.alpha < 1.0.0"""
        assert anyver.compare("1.0", "1.0.0") == 0
        assert anyver.compare("1.0.alpha", "1.0") == -1
        assert anyver.compare("1.0.alpha", "1.0.0") == -1


# ============================================================================
# Mixed types in sort_versions / batch_compare / min / max (Fix #5)
# ============================================================================


class TestMixedTypes:
    def test_sort_versions_mixed(self):
        result = anyver.sort_versions([Version("2.0"), "1.0", Version("0.5")])
        assert [str(v) for v in result] == ["0.5", "1.0", "2.0"]

    def test_sort_versions_all_version_objects(self):
        result = anyver.sort_versions([Version("3.0"), Version("1.0"), Version("2.0")])
        assert [str(v) for v in result] == ["1.0", "2.0", "3.0"]

    def test_batch_compare_mixed(self):
        result = anyver.batch_compare(
            [
                (Version("1.0"), "2.0"),
                ("2.0", Version("1.0")),
                (Version("1.0"), Version("1.0")),
            ]
        )
        assert result == [-1, 1, 0]

    def test_max_version_mixed(self):
        result = anyver.max_version([Version("1.0"), "3.0", Version("2.0")])
        assert str(result) == "3.0"

    def test_min_version_mixed(self):
        result = anyver.min_version([Version("1.0"), "3.0", Version("2.0")])
        assert str(result) == "1.0"

    def test_max_version_returns_original_type(self):
        v = Version("3.0")
        result = anyver.max_version(["1.0", v, "2.0"])
        assert isinstance(result, Version)

    def test_min_version_returns_original_type(self):
        result = anyver.min_version(["1.0", "3.0", "2.0"])
        assert isinstance(result, str)


# ============================================================================
# Strict SemVer validation (Fix #2)
# ============================================================================


class TestSemVerStrictValidation:
    def test_leading_zero_major(self):
        with pytest.raises(ValueError):
            anyver.compare_semver_strict("01.0.0", "1.0.0")

    def test_leading_zero_minor(self):
        with pytest.raises(ValueError):
            anyver.compare_semver_strict("1.01.0", "1.0.0")

    def test_leading_zero_patch(self):
        with pytest.raises(ValueError):
            anyver.compare_semver_strict("1.0.01", "1.0.0")

    def test_leading_zero_prerelease(self):
        with pytest.raises(ValueError):
            anyver.compare_semver_strict("1.0.0-01", "1.0.0")

    def test_empty_prerelease(self):
        with pytest.raises(ValueError):
            anyver.compare_semver_strict("1.0.0-", "1.0.0")

    def test_empty_prerelease_ident(self):
        with pytest.raises(ValueError):
            anyver.compare_semver_strict("1.0.0-alpha..1", "1.0.0")

    def test_valid_prerelease_with_hyphen(self):
        """SemVer allows hyphens in prerelease identifiers."""
        assert anyver.compare_semver_strict("1.0.0-alpha-1", "1.0.0") == -1

    def test_zero_parts_ok(self):
        """Single zero in version parts is valid."""
        assert anyver.compare_semver_strict("0.0.0", "0.0.1") == -1

    def test_zero_prerelease_ok(self):
        """Single zero as prerelease identifier is valid."""
        assert anyver.compare_semver_strict("1.0.0-0", "1.0.0") == -1


# ============================================================================
# Numeric overflow (Fix #1)
# ============================================================================


class TestOverflow:
    def test_overflow_does_not_become_zero(self):
        """Oversized numeric segments saturate at max, not 0."""
        v = Version("99999999999999999999999999999999")
        assert v.major > 0

    def test_overflow_greater_than_normal(self):
        assert anyver.compare("99999999999999999999999999999999", "999") == 1


# ============================================================================
# satisfies() — constraint matching (single + compound)
# ============================================================================


class TestSatisfies:
    @pytest.mark.parametrize(
        "version,constraint,expected",
        [
            # single-op constraints
            ("1.5.0", ">=1.0.0", True),
            ("1.5.0", ">=2.0.0", False),
            ("1.5.0", "<=2.0.0", True),
            ("1.5.0", "<=1.0.0", False),
            ("1.5.0", ">1.0.0", True),
            ("1.5.0", ">1.5.0", False),
            ("1.5.0", "<2.0.0", True),
            ("1.5.0", "<1.5.0", False),
            ("1.5.0", "==1.5.0", True),
            ("1.5.0", "==1.5.1", False),
            ("1.5.0", "!=1.0.0", True),
            ("1.5.0", "!=1.5.0", False),
            # trailing-zero equivalence flows through
            ("1.0.0", "==1.0", True),
            ("1.0", "==1.0.0", True),
        ],
    )
    def test_single_constraint(self, version, constraint, expected):
        assert anyver.satisfies(version, constraint) is expected

    @pytest.mark.parametrize(
        "version,constraint,expected",
        [
            # ranges
            ("1.5.0", ">=1.0.0,<2.0.0", True),
            ("2.0.0", ">=1.0.0,<2.0.0", False),  # upper bound exclusive
            ("0.9.0", ">=1.0.0,<2.0.0", False),  # below lower
            # ranges with spaces (parse_constraint trims each part)
            ("1.5.0", ">=1.0.0, <2.0.0", True),
            ("1.5.0", " >= 1.0.0 , < 2.0.0 ", True),
            # three-part constraint — all must match
            ("1.5.0", ">=1.0.0,<2.0.0,!=1.5.1", True),
            ("1.5.1", ">=1.0.0,<2.0.0,!=1.5.1", False),
        ],
    )
    def test_compound_constraint(self, version, constraint, expected):
        assert anyver.satisfies(version, constraint) is expected

    def test_ecosystem_semver_strict(self):
        # In strict SemVer, numeric prerelease identifiers sort before alpha.
        assert anyver.satisfies("1.0.0-alpha.1", "<1.0.0-alpha.beta", ecosystem="semver") is True

    def test_invalid_constraint_raises(self):
        with pytest.raises(ValueError):
            anyver.satisfies("1.0.0", "1.0.0")  # no operator

    def test_invalid_version_for_ecosystem_raises(self):
        with pytest.raises(ValueError):
            anyver.satisfies("1.0", ">=1.0.0", ecosystem="semver")


# ============================================================================
# stable_versions()
# ============================================================================


class TestStableVersions:
    def test_filters_prereleases(self):
        versions = ["1.0.0", "2.0.0-alpha", "2.0.0-rc1", "2.0.0", "1.5.0-beta"]
        result = anyver.stable_versions(versions)
        assert result == ["1.0.0", "2.0.0"]

    def test_keeps_postreleases(self):
        # post-releases are stable
        versions = ["1.0.0", "1.0.post1", "1.0.0-alpha"]
        result = anyver.stable_versions(versions)
        assert result == ["1.0.0", "1.0.post1"]

    def test_empty_input(self):
        assert anyver.stable_versions([]) == []

    def test_all_prerelease(self):
        assert anyver.stable_versions(["1.0-alpha", "2.0-rc1"]) == []

    def test_accepts_version_objects(self):
        versions = [Version("1.0.0"), Version("2.0.0-rc1"), Version("2.0.0")]
        result = anyver.stable_versions(versions)
        assert [str(v) for v in result] == ["1.0.0", "2.0.0"]

    def test_mixed_types(self):
        versions = ["1.0.0", Version("2.0.0-rc1"), Version("2.0.0"), "1.5.0-beta"]
        result = anyver.stable_versions(versions)
        assert [str(v) for v in result] == ["1.0.0", "2.0.0"]

    def test_preserves_order(self):
        # Filtering must not reorder
        versions = ["2.0.0", "1.0.0", "3.0.0-rc1", "1.5.0"]
        assert anyver.stable_versions(versions) == ["2.0.0", "1.0.0", "1.5.0"]

    def test_ecosystem_validation_rejects_invalid(self):
        with pytest.raises(ValueError):
            anyver.stable_versions(["1.0"], ecosystem="semver")


# ============================================================================
# latest_stable()
# ============================================================================


class TestLatestStable:
    def test_picks_latest_stable(self):
        versions = ["1.0.0", "2.0.0-rc1", "2.0.0", "1.5.0-beta"]
        assert anyver.latest_stable(versions) == "2.0.0"

    def test_ignores_prereleases_higher_than_stable(self):
        # A prerelease of a higher version must not beat a lower stable
        versions = ["1.0.0", "2.0.0-rc1"]
        assert anyver.latest_stable(versions) == "1.0.0"

    def test_includes_postreleases(self):
        versions = ["1.0.0", "1.0.post1"]
        assert anyver.latest_stable(versions) == "1.0.post1"

    def test_accepts_version_objects(self):
        versions = [Version("1.0.0"), Version("2.0.0-rc1"), Version("2.0.0")]
        result = anyver.latest_stable(versions)
        assert str(result) == "2.0.0"

    def test_empty_raises(self):
        with pytest.raises(ValueError):
            anyver.latest_stable([])

    def test_all_prerelease_raises(self):
        with pytest.raises(ValueError):
            anyver.latest_stable(["1.0-alpha", "2.0-rc1"])

    def test_semver_ecosystem(self):
        versions = ["1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0"]
        assert anyver.latest_stable(versions, ecosystem="semver") == "1.0.0"


# ============================================================================
# bump_major / bump_minor / bump_patch
# ============================================================================


class TestBumpHelpers:
    @pytest.mark.parametrize(
        "version,expected",
        [
            ("1.2.3", "2.0.0"),
            ("0.0.1", "1.0.0"),
            ("5", "6.0.0"),  # single-segment input
            ("1.2.3-alpha", "2.0.0"),  # prerelease stripped
            ("v1.2.3", "2.0.0"),  # v-prefix handled
        ],
    )
    def test_bump_major(self, version, expected):
        assert anyver.bump_major(version) == expected

    @pytest.mark.parametrize(
        "version,expected",
        [
            ("1.2.3", "1.3.0"),
            ("0.0.1", "0.1.0"),
            ("1.2.3-alpha", "1.3.0"),
            ("v1.2.3", "1.3.0"),
        ],
    )
    def test_bump_minor(self, version, expected):
        assert anyver.bump_minor(version) == expected

    @pytest.mark.parametrize(
        "version,expected",
        [
            ("1.2.3", "1.2.4"),
            ("0.0.0", "0.0.1"),
            ("1.2.3-alpha", "1.2.4"),
            ("v1.2.3", "1.2.4"),
        ],
    )
    def test_bump_patch(self, version, expected):
        assert anyver.bump_patch(version) == expected

    def test_bump_major_no_numeric_first_segment(self):
        # Non-numeric first segment → defaults to 1.0.0
        assert anyver.bump_major("alpha") == "1.0.0"


# ============================================================================
# bump_prerelease / next_stable
# ============================================================================


class TestBumpPrerelease:
    def test_fresh_from_release(self):
        assert anyver.bump_prerelease("1.2.3") == "1.2.3-alpha.0"

    def test_increment_same_tag(self):
        assert anyver.bump_prerelease("1.2.3-alpha.1") == "1.2.3-alpha.2"

    def test_tag_switch_resets_counter(self):
        assert anyver.bump_prerelease("1.2.3-alpha.5", "beta") == "1.2.3-beta.0"

    def test_custom_tag(self):
        assert anyver.bump_prerelease("1.2.3", "rc") == "1.2.3-rc.0"
        assert anyver.bump_prerelease("1.2.3-rc.2", "rc") == "1.2.3-rc.3"

    def test_missing_parts_fill_zero(self):
        assert anyver.bump_prerelease("1") == "1.0.0-alpha.0"


class TestNextStable:
    @pytest.mark.parametrize(
        "version,expected",
        [
            ("1.2.3", "1.2.3"),
            ("1.2.3-alpha.1", "1.2.3"),
            ("1.2.3-rc.2+build", "1.2.3"),
            ("v1.0", "1.0.0"),
            ("1.2", "1.2.0"),
        ],
    )
    def test_strip_prerelease(self, version, expected):
        assert anyver.next_stable(version) == expected


# ============================================================================
# Pickle / copy / str comparison / classmethods
# ============================================================================


class TestPickle:
    def test_roundtrip(self):
        import pickle

        v = Version("1!2.3.4.post1+local", ecosystem="pep440")
        p = pickle.loads(pickle.dumps(v))
        assert p == v
        assert p.ecosystem == v.ecosystem
        assert p.raw == v.raw

    def test_roundtrip_auto(self):
        import pickle

        v = Version("1.2.3")
        p = pickle.loads(pickle.dumps(v))
        assert p == v
        assert p.ecosystem == v.ecosystem

    def test_deepcopy(self):
        import copy

        v = Version("1.0~rc1", ecosystem="debian")
        d = copy.deepcopy(v)
        assert d == v
        assert d.ecosystem == v.ecosystem


class TestStrComparison:
    def test_eq_str(self):
        assert Version("1.0") != "1.0.0"
        assert Version("1.0").compare("1.0.0") == 0

    def test_lt_str(self):
        assert Version("1.0") < "2.0"

    def test_ge_str(self):
        assert Version("2.0") >= "1.5"

    def test_ne_str(self):
        assert Version("1.0") != "2.0"

    def test_notimplemented_other_type(self):
        # Non-Version, non-str falls back to Python's rules → != returns True,
        # == returns False; no TypeError.
        assert (Version("1.0") == 123) is False
        assert (Version("1.0") != 123) is True

    def test_ordering_with_other_type_raises(self):
        import pytest

        with pytest.raises(TypeError):
            _ = Version("1.0") < 123


class TestParseClassmethods:
    def test_parse(self):
        v = Version.parse("1.2.3")
        assert v == Version("1.2.3")

    def test_parse_with_ecosystem(self):
        v = Version.parse("1!2.0", ecosystem="pep440")
        assert v.epoch == 1

    def test_parse_raises_on_invalid(self):
        import pytest

        with pytest.raises(ValueError):
            Version.parse("not-a-version", ecosystem="semver")

    def test_try_parse_valid(self):
        assert Version.try_parse("1.2.3") == Version("1.2.3")

    def test_try_parse_invalid(self):
        assert Version.try_parse("not-a-version", ecosystem="semver") is None


# ============================================================================
# Extended satisfies ranges
# ============================================================================


class TestSatisfiesShorthand:
    @pytest.mark.parametrize(
        "version,constraint,expected",
        [
            # caret
            ("1.2.3", "^1.0.0", True),
            ("1.9.9", "^1.0.0", True),
            ("2.0.0", "^1.0.0", False),
            ("0.2.5", "^0.2.3", True),
            ("0.3.0", "^0.2.3", False),
            ("0.0.3", "^0.0.3", True),
            ("0.0.4", "^0.0.3", False),
            # tilde
            ("1.2.5", "~1.2.3", True),
            ("1.3.0", "~1.2.3", False),
            ("1.2.0", "~1.2", True),
            ("1.3.0", "~1.2", False),
            ("1.5.0", "~1", True),
            ("2.0.0", "~1", False),
            # x-range
            ("1.2.5", "1.2.x", True),
            ("1.3.0", "1.2.x", False),
            ("1.0.0", "1.x", True),
            ("2.0.0", "1.x", False),
            ("99.0.0", "*", True),
            # OR
            ("1.5.0", "^1.0.0 || ^2.0.0", True),
            ("2.3.0", "^1.0.0 || ^2.0.0", True),
            ("3.0.0", "^1.0.0 || ^2.0.0", False),
            # mixed
            ("1.5.0", ">=1.0.0,<2.0.0", True),
            ("1.5.0", ">=1.0.0 || >=3.0.0", True),
        ],
    )
    def test_shorthand(self, version, constraint, expected):
        assert anyver.satisfies(version, constraint) is expected


class TestModuleSurface:
    def test_version_attribute(self):
        # should be a string, not empty
        assert isinstance(anyver.__version__, str)
        assert anyver.__version__

    def test_py_typed_marker_present(self):
        import os

        import anyver as pkg

        pkg_dir = os.path.dirname(pkg.__file__)
        assert os.path.exists(os.path.join(pkg_dir, "py.typed"))


# ============================================================================
# PEP 440 local-version ordering (public/public > public/no-local) — the
# generic parser used to drop `+LOCAL` entirely.
# ============================================================================


class TestPep440LocalVersion:
    def test_local_sorts_after_release(self):
        assert anyver.compare("1.0+abc", "1.0", ecosystem="pep440") == 1
        assert anyver.compare("1.0", "1.0+abc", ecosystem="pep440") == -1

    def test_local_equal_to_self(self):
        assert anyver.compare("1.0+abc", "1.0+abc", ecosystem="pep440") == 0

    def test_local_lex_ordering(self):
        assert anyver.compare("1.0+abc", "1.0+abd", ecosystem="pep440") == -1
        assert anyver.compare("1.0+abd", "1.0+abc", ecosystem="pep440") == 1

    def test_local_longer_wins_when_prefix_matches(self):
        assert anyver.compare("1.0+a.1", "1.0+a", ecosystem="pep440") == 1

    def test_local_numeric_beats_alpha(self):
        # Per PEP 440: numeric segments sort greater than alpha.
        assert anyver.compare("1.0+1", "1.0+a", ecosystem="pep440") == 1

    def test_local_separator_normalization(self):
        # PEP 440 treats `.`, `-`, `_` as equivalent separators in local versions.
        assert anyver.compare("1.0+a.b", "1.0+a-b", ecosystem="pep440") == 0
        assert anyver.compare("1.0+a.b", "1.0+a_b", ecosystem="pep440") == 0

    def test_public_ordering_still_wins(self):
        # Public part takes precedence over local.
        assert anyver.compare("1.0+zzz", "2.0", ecosystem="pep440") == -1
        assert anyver.compare("2.0", "1.0+zzz", ecosystem="pep440") == 1


# ============================================================================
# Maven release-alias qualifiers (`final`, `ga`, `release`) compare equal
# to the bare release — the generic parser used to treat them as unknown text
# and sort `1.0-final` below `1.0`.
# ============================================================================


class TestMavenReleaseAliases:
    @pytest.mark.parametrize("alias", ["final", "ga", "release"])
    def test_alias_equal_to_release(self, alias):
        assert anyver.compare(f"1.0-{alias}", "1.0", ecosystem="maven") == 0
        assert anyver.compare(f"1.0-{alias}", "1.0.0", ecosystem="maven") == 0

    def test_alias_below_sp(self):
        # Maven qualifier ordering: release < sp.
        assert anyver.compare("1.0-final", "1.0-sp-1", ecosystem="maven") == -1

    def test_alias_above_snapshot(self):
        assert anyver.compare("1.0-SNAPSHOT", "1.0-final", ecosystem="maven") == -1
        assert anyver.compare("1.0-SNAPSHOT", "1.0-ga", ecosystem="maven") == -1

    def test_alias_in_hash(self):
        # Hash contract: equal versions must hash equal.
        assert hash(Version("1.0-final", ecosystem="maven")) == hash(
            Version("1.0", ecosystem="maven")
        )

    def test_alias_works_in_generic_mode_too(self):
        # Also covered by the generic comparator since normalized() is shared.
        assert anyver.compare("1.0-final", "1.0") == 0


# ============================================================================
# Correctness hardening, ranges, security interop, and new ecosystems
# ============================================================================


class TestCorrectnessHardening:
    def test_go_requires_lowercase_v(self):
        with pytest.raises(ValueError):
            anyver.compare("1.0.0", "1.0.1", ecosystem="go")
        with pytest.raises(ValueError):
            anyver.compare("V1.0.0", "V1.0.1", ecosystem="go")
        assert anyver.compare("v1.0.0", "v1.0.1", ecosystem="go") == -1

    def test_pep440_local_sort_key_isomorphic(self):
        versions = ["1.0", "1.0+abc", "1.0+abd", "1.0+abd.1"]
        by_key = sorted(versions, key=lambda v: Version(v, ecosystem="pep440").sort_key())
        assert by_key == versions
        for left, right in zip(by_key, by_key[1:], strict=False):
            assert anyver.compare(left, right, ecosystem="pep440") == -1


class TestRangeCore:
    def test_range_contains_basic(self):
        assert anyver.range_contains("1.5.0", ">=1.0.0,<2.0.0")
        assert not anyver.range_contains("2.0.0", ">=1.0.0,<2.0.0")

    def test_range_contains_shorthand(self):
        assert anyver.range_contains("1.2.5", "^1.2.3")
        assert not anyver.range_contains("2.0.0", "^1.2.3")
        assert anyver.range_contains("1.2.7", "1.2.x")

    def test_ranges_intersect(self):
        assert anyver.ranges_intersect(">=1.0.0,<2.0.0", ">=1.5.0,<3.0.0")
        assert not anyver.ranges_intersect(">=1.0.0,<2.0.0", ">=2.0.0,<3.0.0")

    def test_interval_range(self):
        assert anyver.range_contains("1.5.0", "[1.0.0,2.0.0)")
        assert not anyver.range_contains("2.0.0", "[1.0.0,2.0.0)")


class TestSecurityInterop:
    def test_purl_parse_and_build(self):
        purl = "pkg:npm/%40scope/name@1.2.3"
        parsed = anyver.parse_purl(purl)
        assert parsed["type"] == "npm"
        assert parsed["name"] == "name"
        assert parsed["version"] == "1.2.3"
        assert parsed["ecosystem"] == "npm"
        assert anyver.build_purl("npm", "name", "1.2.3", "%40scope") == purl

    def test_vers_contains(self):
        vers = anyver.build_vers("npm", ">=1.0.0,<2.0.0")
        assert vers == "vers:npm/>=1.0.0|<2.0.0"
        assert anyver.vers_contains(vers, "1.5.0")
        assert not anyver.vers_contains(vers, "2.0.0")

    def test_purl_types_that_reuse_another_order(self):
        for package_type, ecosystem in [
            ("hackage", "hackage"),
            ("alpm", "arch"),
            ("opam", "debian"),
            ("vscode-extension", "semver"),
            ("cocoapods", "generic"),
            ("otp", "generic"),
            ("bitnami", "bitnami"),
        ]:
            assert anyver.purl_ecosystem(f"pkg:{package_type}/name@1.2.3") == ecosystem
        # Versions that are commits have no order to offer.
        assert anyver.purl_ecosystem("pkg:github/owner/name@1.2.3") is None

    def test_osv_affected_events(self):
        affected = {
            "package": {"ecosystem": "npm", "name": "demo"},
            "ranges": [
                {
                    "type": "SEMVER",
                    "events": [{"introduced": "1.0.0"}, {"fixed": "1.2.0"}],
                }
            ],
        }
        assert anyver.osv_affected("1.1.0", affected)
        assert not anyver.osv_affected("1.2.0", affected)


class TestVersSpec:
    """VERS strings follow the PURL-spec grammar: `|`-separated constraints
    evaluated as a set, and PURL type names as the versioning scheme."""

    def test_pipe_separator(self):
        vers = "vers:npm/>=2.0.0|<5.0.0"
        assert not anyver.vers_contains(vers, "1.0.0")
        assert anyver.vers_contains(vers, "2.0.0")
        assert anyver.vers_contains(vers, "3.0.0")
        assert not anyver.vers_contains(vers, "5.0.0")
        assert not anyver.vers_contains(vers, "9.0.0")

    def test_constraints_are_a_set_not_a_conjunction(self):
        vers = "vers:npm/1.2.3|>=2.0.0|<5.0.0"
        assert anyver.vers_contains(vers, "1.2.3")
        assert not anyver.vers_contains(vers, "1.5.0")
        assert anyver.vers_contains(vers, "3.0.0")

    def test_pypi_scheme(self):
        assert anyver.build_vers("pypi", ">=1.0|<2.0") == "vers:pypi/>=1.0|<2.0"
        assert anyver.vers_contains("vers:pypi/>=1.0|<2.0", "1.5")
        assert not anyver.vers_contains("vers:pypi/>=1.0|<2.0", "2.0")

    def test_pep440_alias_emits_pypi_scheme(self):
        assert anyver.build_vers("pep440", ">=1.0") == "vers:pypi/>=1.0"

    def test_exclusion(self):
        vers = "vers:npm/>=1.0.0|<5.0.0|!=2.0.0"
        assert anyver.vers_contains(vers, "1.5.0")
        assert not anyver.vers_contains(vers, "2.0.0")

    def test_wildcard(self):
        assert anyver.build_vers("npm", "*") == "vers:npm/*"
        assert anyver.vers_contains("vers:npm/*", "0.0.1")

    def test_empty_range_rejected(self):
        with pytest.raises(ValueError):
            anyver.build_vers("npm", "")
        with pytest.raises(ValueError):
            anyver.vers_contains("vers:npm/", "1.0.0")


class TestOsvAffected:
    def test_multiple_introduced_fixed_pairs(self):
        """Each introduced→fixed pair is its own affected window; folding them
        into one interval would hide every window but the last."""
        affected = {
            "package": {"ecosystem": "npm", "name": "demo"},
            "ranges": [
                {
                    "type": "SEMVER",
                    "events": [
                        {"introduced": "0"},
                        {"fixed": "1.2.0"},
                        {"introduced": "2.0.0"},
                        {"fixed": "2.3.0"},
                    ],
                }
            ],
        }
        assert anyver.osv_affected("1.0.0", affected)
        assert anyver.osv_affected("1.1.9", affected)
        assert not anyver.osv_affected("1.2.0", affected)
        assert not anyver.osv_affected("1.9.0", affected)
        assert anyver.osv_affected("2.1.0", affected)
        assert not anyver.osv_affected("2.3.0", affected)
        assert not anyver.osv_affected("3.0.0", affected)

    def test_introduced_without_fixed_runs_to_infinity(self):
        affected = {
            "package": {"ecosystem": "npm", "name": "demo"},
            "ranges": [{"type": "SEMVER", "events": [{"introduced": "2.0.0"}]}],
        }
        assert not anyver.osv_affected("1.0.0", affected)
        assert anyver.osv_affected("99.0.0", affected)

    def test_introduced_zero_without_fixed_affects_everything(self):
        affected = {
            "package": {"ecosystem": "npm", "name": "demo"},
            "ranges": [{"type": "SEMVER", "events": [{"introduced": "0"}]}],
        }
        assert anyver.osv_affected("0.0.1", affected)
        assert anyver.osv_affected("99.0.0", affected)

    def test_last_affected_is_inclusive(self):
        affected = {
            "package": {"ecosystem": "npm", "name": "demo"},
            "ranges": [
                {
                    "type": "ECOSYSTEM",
                    "events": [{"introduced": "1.0.0"}, {"last_affected": "1.2.0"}],
                }
            ],
        }
        assert anyver.osv_affected("1.2.0", affected)
        assert not anyver.osv_affected("1.2.1", affected)

    def test_pypi_ecosystem_name(self):
        affected = {
            "package": {"ecosystem": "PyPI", "name": "demo"},
            "ranges": [{"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": "1.2"}]}],
        }
        assert anyver.osv_affected("1.0", affected)
        assert not anyver.osv_affected("1.2", affected)

    def test_distro_ecosystem_with_release_suffix(self):
        affected = {
            "package": {"ecosystem": "Debian:11", "name": "demo"},
            "ranges": [{"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": "1.2-1"}]}],
        }
        assert anyver.osv_affected("1.1-1", affected)
        assert not anyver.osv_affected("1.2-1", affected)

    def test_unknown_ecosystem_raises_unless_opted_in(self):
        """A heuristic comparator is never chosen silently: an unrecognised
        ecosystem is an error until the caller asks for `generic`."""
        affected = {
            "package": {"ecosystem": "OSS-Fuzz", "name": "demo"},
            "ranges": [{"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": "1.2.0"}]}],
        }
        with pytest.raises(ValueError, match="unsupported OSV ecosystem"):
            anyver.osv_affected("1.0.0", affected)
        assert anyver.osv_affected("1.0.0", affected, ecosystem="generic")
        assert not anyver.osv_affected("1.2.0", affected, ecosystem="generic")

    def test_unknown_ecosystem_is_resolved_only_when_compared(self):
        """`SEMVER` and `GIT` ranges and exact `versions` matches never need the
        package ecosystem."""
        record = {
            "package": {"ecosystem": "OSS-Fuzz", "name": "demo"},
            "ranges": [{"type": "GIT", "events": [{"introduced": "abc123"}]}],
            "versions": ["abc123"],
        }
        assert anyver.osv_affected("abc123", record)
        assert not anyver.osv_affected("def456", record)
        semver_only = {
            "package": {"ecosystem": "OSS-Fuzz", "name": "demo"},
            "ranges": [{"type": "SEMVER", "events": [{"introduced": "1.0.0"}, {"fixed": "2.0.0"}]}],
        }
        assert anyver.osv_affected("1.5.0", semver_only)
        assert not anyver.osv_affected("2.0.0", semver_only)

    def test_osv_ecosystem_resolves_names(self):
        assert anyver.osv_ecosystem("Debian:11") == "debian"
        assert anyver.osv_ecosystem("PyPI") == "pep440"
        assert anyver.osv_ecosystem("Go") == "semver"
        assert anyver.osv_ecosystem("Haskell Hackage") == "hackage"
        with pytest.raises(ValueError, match="ecosystem='generic'"):
            anyver.osv_ecosystem("OSS-Fuzz")

    def test_osv_ecosystem_resolves_nested_names(self):
        """A layered ecosystem orders versions like the one it is built on."""
        assert anyver.osv_ecosystem("Root:PyPI") == "pep440"
        assert anyver.osv_ecosystem("Echo:Maven") == "maven"
        assert anyver.osv_ecosystem("Red Hat Lightwell:NuGet") == "nuget"
        assert anyver.osv_ecosystem("Raspberry Pi OS:12") == "debian"
        assert anyver.osv_ecosystem("CentOS:6") == "rpm"
        assert anyver.osv_ecosystem("TuxCare:CentOS-Stream:8") == "rpm"
        assert anyver.osv_ecosystem("TuxCare:RHEL:7") == "rpm"
        assert anyver.osv_ecosystem("TuxCare:npm") == "npm"
        assert anyver.osv_ecosystem("Root:Ubuntu:22.04") == "debian"
        assert anyver.osv_ecosystem("BellSoft Hardened Containers:stream") == "alpine"
        assert anyver.osv_ecosystem("opam") == "debian"
        assert anyver.osv_ecosystem("GHC") == "hackage"
        assert anyver.osv_ecosystem("Kubernetes") == "semver"
        assert anyver.osv_ecosystem("VSCode") == "semver"
        assert anyver.osv_ecosystem("GitHub Actions") == "generic"
        assert anyver.osv_ecosystem("Linux") == "generic"
        assert anyver.osv_ecosystem("Android") == "android"
        assert anyver.osv_ecosystem("Bitnami") == "bitnami"
        # Without the ecosystem it is built on there is nothing to order by.
        for name in ("TuxCare", "Root", "Docker Hardened Images", "TuxCare:NoSuchDistro:1"):
            with pytest.raises(ValueError, match="unsupported OSV ecosystem"):
                anyver.osv_ecosystem(name)

    def test_hardened_rebuilds_order_versions_like_their_distro(self):
        """Version strings as the records write them: a vulnerable release and
        the rebuild that fixes it."""
        records = [
            ("TuxCare:Ubuntu:16.04", "1.0.2g-1ubuntu4.21", "1.0.2g-1ubuntu4.21+tuxcare.els2"),
            (
                "TuxCare:CentOS:8.4",
                "1:1.1.1g-15.el8.4.tuxcare.els1",
                "1:1.1.1g-15.el8.4.tuxcare.els2",
            ),
            (
                "TuxCare:OracleLinux:6",
                "1.0.1e-60.0.1.el6.cloudlinux.ol.els",
                "1.0.1e-62.el6.cloudlinux.els6",
            ),
            ("Azure Linux:3", "1.1.1k-28", "1.1.1k-29"),
            ("Root:Alpine:3.17", "3.0.19-r00077", "3.0.19-r00079"),
            ("Root:Debian:11", "1.1.1w-0+deb11u8.aikido.4", "1.1.1w-0+deb11u8.aikido.5"),
            ("Echo", "3.5.0+e2", "3.5.0+e3"),
            ("Docker Hardened Images:Alpine:3.23", "3.5.7-r0", "3.5.9-r2"),
            ("Docker Hardened Images:Debian:13", "3.5.7-1~deb13u2+dhi0", "3.5.7-1~deb13u3+dhi0"),
            ("CleanStart", "1.1.1a-r0", "1.1.1j-r0"),
            ("BellSoft Hardened Containers:23", "3.0.10-r0", "3.0.12-r5"),
        ]
        for ecosystem, vulnerable, fixed in records:
            affected = {
                "package": {"ecosystem": ecosystem, "name": "demo"},
                "ranges": [
                    {"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": fixed}]}
                ],
            }
            assert anyver.osv_affected(vulnerable, affected), ecosystem
            assert not anyver.osv_affected(fixed, affected), ecosystem

    def test_debian_rebuild_suffix_is_why_generic_is_not_enough(self):
        """The generic order drops everything after `+` and calls a vulnerable
        release fixed, so these records must use the Debian order."""
        affected = {
            "package": {"ecosystem": "Echo", "name": "demo"},
            "ranges": [
                {"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": "3.5.0+e3"}]}
            ],
        }
        assert anyver.osv_affected("3.5.0+e2", affected)
        assert not anyver.osv_affected("3.5.0+e2", affected, ecosystem="generic")

    def test_github_actions_versions_are_tags(self):
        affected = {
            "package": {"ecosystem": "GitHub Actions", "name": "owner/repo"},
            "ranges": [{"type": "ECOSYSTEM", "events": [{"introduced": "0"}, {"fixed": "41"}]}],
        }
        assert anyver.osv_affected("40", affected)
        assert not anyver.osv_affected("41", affected)

    def test_linux_kernel_tags_match_without_the_v_prefix(self):
        affected = {
            "package": {"ecosystem": "Linux", "name": "Kernel"},
            "ranges": [
                {"type": "ECOSYSTEM", "events": [{"introduced": "v6.1.75"}, {"fixed": "v6.1.76"}]}
            ],
        }
        assert anyver.osv_affected("6.1.75", affected)
        assert anyver.osv_affected("v6.1.75", affected)
        assert not anyver.osv_affected("v6.1.76", affected)

    def test_android_versions_are_branch_and_patch_level(self):
        """`<branch>:<security patch level>`. Another branch stays outside the
        window whatever its patch level."""
        affected = {
            "package": {"ecosystem": "Android", "name": "platform/frameworks/base"},
            "versions": ["15"],
            "ranges": [
                {
                    "type": "ECOSYSTEM",
                    "events": [{"introduced": "15:0"}, {"fixed": "15:2026-06-01"}],
                }
            ],
        }
        assert anyver.osv_affected("15:2026-05-01", affected)
        assert not anyver.osv_affected("15:2026-06-01", affected)
        assert not anyver.osv_affected("16:2026-05-01", affected)
        assert not anyver.osv_affected("16-qpr2:2026-05-01", affected)
        assert not anyver.osv_affected("17-next:2026-05-01", affected)

    def test_android_kernel_entry_covers_every_branch(self):
        """Kernel entries are written without a branch: every branch is affected
        below the fixing patch level."""
        kernel = {
            "package": {"ecosystem": "Android", "name": "platform/kernel-6.6"},
            "versions": ["Kernel"],
            "ranges": [
                {"type": "ECOSYSTEM", "events": [{"introduced": ":0"}, {"fixed": ":2026-08-05"}]}
            ],
        }
        assert anyver.osv_affected("16:2026-07-01", kernel)
        assert anyver.osv_affected("16-qpr2:2026-05-01", kernel)
        assert not anyver.osv_affected("16:2026-08-05", kernel)
        assert not anyver.osv_affected("16-qpr2:2026-11-01", kernel)

    def test_bitnami_record_matches_the_application_version(self):
        """A Bitnami record describes the application's version; an image tag
        carries it ahead of the base image and rebuild counter."""
        affected = {
            "package": {"ecosystem": "Bitnami", "name": "wordpress"},
            "ranges": [{"type": "SEMVER", "events": [{"introduced": "0"}, {"fixed": "6.4.3"}]}],
        }
        assert anyver.osv_affected("6.4.2-debian-12-r5", affected)
        assert not anyver.osv_affected("6.4.3-debian-12-r10", affected)
        assert not anyver.osv_affected("7.0.0-debian-12-r0", affected)
        # An explicit ecosystem compares the string as written.
        assert anyver.osv_affected("6.4.3-debian-12-r10", affected, ecosystem="generic")

    def test_go_records_compare_without_the_v_prefix(self):
        affected = {
            "package": {"ecosystem": "Go", "name": "demo"},
            "ranges": [
                {"type": "ECOSYSTEM", "events": [{"introduced": "1.2.0"}, {"fixed": "1.2.4"}]}
            ],
        }
        assert anyver.osv_affected("v1.2.2", affected)
        assert anyver.osv_affected("1.2.2", affected)
        assert not anyver.osv_affected("v1.2.4", affected)

    def test_versions_match_other_spellings_of_the_same_release(self):
        affected = {"package": {"ecosystem": "NuGet"}, "versions": ["1.2.3"]}
        assert anyver.osv_affected("1.2.3.0", affected)
        assert not anyver.osv_affected("1.2.4", affected)
        # An entry the ecosystem cannot parse only matches exactly.
        affected = {"package": {"ecosystem": "PyPI"}, "versions": ["n/a", "1.0"]}
        assert anyver.osv_affected("n/a", affected)
        assert anyver.osv_affected("1.0.0", affected)

    def test_limit_gates_the_whole_range(self):
        """A `limit` gates the whole range: a version is affected only when it
        sorts before at least one listed limit, so a later `introduced` does not
        make versions above the limit affected again."""
        affected = {
            "ranges": [
                {
                    "type": "SEMVER",
                    "events": [
                        {"introduced": "0"},
                        {"limit": "5.2.0"},
                        {"introduced": "6.0.0"},
                        {"fixed": "6.0.3"},
                    ],
                }
            ]
        }
        for version, expected in [
            ("4.0.0", True),
            ("5.2.0", False),
            ("5.9.9", False),
            ("6.0.0", False),
            ("6.0.1", False),
            ("6.0.3", False),
        ]:
            assert anyver.osv_affected(version, affected) is expected, version

    def test_events_are_ordered_before_evaluation(self):
        """A `fixed` listed before its `introduced` still reads as one window."""
        affected = {
            "ranges": [{"type": "SEMVER", "events": [{"fixed": "1.2.0"}, {"introduced": "1.0.0"}]}]
        }
        assert not anyver.osv_affected("0.5.0", affected)
        assert anyver.osv_affected("1.1.0", affected)
        assert not anyver.osv_affected("2.0.0", affected)

    def test_git_ranges_are_skipped(self):
        """GIT ranges carry commit hashes, not versions."""
        affected = {
            "package": {"ecosystem": "npm", "name": "demo"},
            "ranges": [
                {
                    "type": "GIT",
                    "repo": "https://example.invalid/demo",
                    "events": [{"introduced": "abc123def"}, {"fixed": "ff0011aa"}],
                }
            ],
        }
        assert not anyver.osv_affected("1.0.0", affected)

    def test_git_range_falls_through_to_versions_list(self):
        affected = {
            "package": {"ecosystem": "npm", "name": "demo"},
            "ranges": [{"type": "GIT", "events": [{"introduced": "abc123"}, {"fixed": "def456"}]}],
            "versions": ["1.0.0"],
        }
        assert anyver.osv_affected("1.0.0", affected)
        assert not anyver.osv_affected("2.0.0", affected)


class TestRangeHardening:
    def test_empty_range_is_rejected(self):
        """A blank range must not silently match every version."""
        for spec in ["", "   ", ","]:
            with pytest.raises(ValueError):
                anyver.satisfies("1.0.0", spec)

    def test_star_still_matches_everything(self):
        assert anyver.satisfies("0.0.1", "*")
        assert anyver.satisfies("99.0.0", "*")

    def test_intersect_is_order_independent(self):
        assert not anyver.ranges_intersect(">=2.0,>=1.0", "<1.5")
        assert not anyver.ranges_intersect(">=1.0,>=2.0", "<1.5")

    def test_intersect_respects_not_equals(self):
        assert not anyver.ranges_intersect(">=1.0,<=1.0", "!=1.0")
        assert anyver.ranges_intersect(">=1.0,<=2.0", "!=1.0")

    def test_operator_with_wildcard(self):
        assert anyver.satisfies("1.2.5", ">=1.2.x")
        assert not anyver.satisfies("1.1.9", ">=1.2.x")
        assert anyver.satisfies("1.2.9", "<=1.2.x")
        assert not anyver.satisfies("1.3.0", "<=1.2.x")
        assert anyver.satisfies("1.3.0", ">1.2.x")
        assert not anyver.satisfies("1.2.9", ">1.2.x")


class TestVersionEqualityIsTotal:
    """`__eq__` must answer for any string, or `in` and dict lookups break."""

    def test_eq_with_unparseable_string_is_false(self):
        v = Version("1.0.0", ecosystem="semver")
        assert not (v == "not-a-version")
        assert v != "not-a-version"

    def test_membership_does_not_raise(self):
        v = Version("1.0.0", ecosystem="semver")
        assert "not-a-version" not in [v]
        assert v in [v]

    def test_eq_with_valid_string_is_false(self):
        v = Version("1.0.0", ecosystem="semver")
        assert v != "1.0.0"
        assert v.compare("1.0.0") == 0
        assert v != "2.0.0"

    def test_ordering_against_unparseable_string_still_raises(self):
        v = Version("1.0.0", ecosystem="semver")
        with pytest.raises(ValueError):
            _ = v < "not-a-version"

    def test_eq_with_non_string_is_not_implemented(self):
        assert Version("1.0.0") != 42
        assert not (Version("1.0.0") == 42)


class TestNewEcosystems:
    @pytest.mark.parametrize(
        "ecosystem,a,b",
        [
            ("conda", "1.0", "1.1"),
            ("arch", "1:1.0", "2:1.0"),
            ("gentoo", "1.0_alpha", "1.0"),
            ("cran", "1.0-1", "1.0-2"),
            ("spack", "1.0", "2.0"),
            ("terraform", "1.0.0", "1.1.0"),
            ("cpan", "1.0", "1.1"),
            ("nix", "1.0", "1.1"),
            ("homebrew", "1.0", "1.1"),
            ("freebsd", "1.0", "1.1"),
        ],
    )
    def test_generic_new_ecosystem_modes(self, ecosystem, a, b):
        assert anyver.compare(a, b, ecosystem=ecosystem) == -1

    @pytest.mark.parametrize("ecosystem", ["dart", "julia", "helm"])
    def test_semver_new_ecosystem_modes(self, ecosystem):
        assert anyver.compare("1.0.0", "1.0.1", ecosystem=ecosystem) == -1


# ============================================================================
# Android security bulletins name a version as `<branch>:<security patch
# level>` (see src/strategies/android.rs).
# ============================================================================


class TestAndroidVersions:
    def test_patch_level_orders_within_a_branch(self):
        versions = ["15:2026-11-01", "15:0", "15:2026-01-01", "15:2026-06-01"]
        assert anyver.sort_versions(versions, ecosystem="android") == [
            "15:0",
            "15:2026-01-01",
            "15:2026-06-01",
            "15:2026-11-01",
        ]

    def test_bare_branch_starts_its_line(self):
        start = anyver.Version("15:0", ecosystem="android")
        assert anyver.Version("15", ecosystem="android") == start
        assert start < anyver.Version("15:2026-06-01", ecosystem="android")

    def test_colon_is_not_an_epoch(self):
        assert anyver.compare("16-qpr2:2026-06-01", "1:2026-11-01", ecosystem="android") > 0
        assert anyver.compare("12L", "12", ecosystem="android") > 0
        assert anyver.compare("12l", "12L:0", ecosystem="android") == 0

    @pytest.mark.parametrize("version", ["", ":", "15:", "15:June", "15:2026-06-01:x"])
    def test_malformed_versions_are_rejected(self, version):
        with pytest.raises(ValueError):
            anyver.Version(version, ecosystem="android")

    def test_sort_key_matches_comparison(self):
        versions = ["15", "15:0", "14:2026-11-01", "16-qpr2:0", "12L", "17-next:2026-06-01", ":0"]
        for a, b in product(versions, repeat=2):
            va = anyver.Version(a, ecosystem="android")
            vb = anyver.Version(b, ecosystem="android")
            assert (va.sort_key() < vb.sort_key()) == (va < vb), (a, b)
            assert (va.sort_key() == vb.sort_key()) == (va == vb), (a, b)


# ============================================================================
# A Bitnami image tag is the application's version followed by the base image
# and rebuild counter (see src/strategies/bitnami.rs).
# ============================================================================


class TestBitnamiTags:
    def test_rebuild_ranks_above_the_release(self):
        tags = ["6.4.3-debian-12-r10", "6.4.2", "6.4.4-debian-12-r0", "6.4.3-debian-12-r0"]
        assert anyver.sort_versions(tags, ecosystem="bitnami") == [
            "6.4.2",
            "6.4.3-debian-12-r0",
            "6.4.3-debian-12-r10",
            "6.4.4-debian-12-r0",
        ]

    def test_bare_version_is_the_release_before_any_rebuild(self):
        assert anyver.compare("6.4.3", "6.4.3-debian-12-r0", ecosystem="bitnami") == 0
        assert anyver.compare("6.4.3", "6.4.3-debian-12-r10", ecosystem="bitnami") == -1

    @pytest.mark.parametrize(
        "tag",
        ["6.4.3-debian-12-r10", "6.4.3-debian-11-r3", "6.4.3-ol-7-r0", "6.4.3-alpine-3.18-r2"],
    )
    def test_base_image_is_not_part_of_the_version(self, tag):
        bare = f"6.4.3-r{tag.rsplit('-r', 1)[1]}"
        assert anyver.compare(tag, bare, ecosystem="bitnami") == 0

    def test_segments_keep_the_application_numbers(self):
        tag = anyver.Version("6.4.3-debian-12-r10", ecosystem="bitnami")
        assert tag.release() == (6, 4, 3)
        assert not tag.is_prerelease

    def test_suffixes_of_the_application_version_are_kept(self):
        assert anyver.compare("1.0.0-rc-2", "1.0.0", ecosystem="bitnami") == -1
        assert anyver.compare("10.1.5-jdk17-debian-11-r0", "10.1.5-jdk17", ecosystem="bitnami") == 0

    @pytest.mark.parametrize("tag", ["", " ", "-r5"])
    def test_malformed_tags_are_rejected(self, tag):
        with pytest.raises(ValueError):
            anyver.Version(tag, ecosystem="bitnami")

    def test_sort_key_matches_comparison(self):
        tags = ["6.4.2", "6.4.3", "6.4.3-r10", "6.4.3-debian-12-r10", "1.0.0-rc-2", "latest"]
        for a, b in product(tags, repeat=2):
            va = anyver.Version(a, ecosystem="bitnami")
            vb = anyver.Version(b, ecosystem="bitnami")
            assert (va.sort_key() < vb.sort_key()) == (va < vb), (a, b)
            assert (va.sort_key() == vb.sort_key()) == (va == vb), (a, b)

    def test_osv_window_bounds_are_application_versions(self):
        affected = {
            "package": {"ecosystem": "Bitnami", "name": "wordpress"},
            "ranges": [
                {"type": "ECOSYSTEM", "events": [{"introduced": "6.0.0"}, {"fixed": "6.4.3"}]}
            ],
        }
        assert anyver.osv_affected("6.4.2-debian-12-r5", affected)
        assert not anyver.osv_affected("6.4.3-debian-12-r0", affected)


# ============================================================================
# Maven mode implements Apache Maven's ComparableVersion (see
# src/strategies/maven.rs). These cover the behaviour that differs from the
# generic comparator, plus the hash contract that Maven's canonicalization
# would otherwise break.
# ============================================================================


class TestMavenComparableVersion:
    @pytest.mark.parametrize(
        "a,b,expected",
        [
            ("1.0-jre", "1.0", 1),  # unknown qualifiers outrank the release
            ("1.0-sp-1", "1.0-foo", -1),
            ("1.0-a", "1.0-alpha", 1),  # `a` expands only before a digit
            ("1-a1", "1-alpha-1", 0),
            ("1-1", "1.1", -1),  # `-` nests, `.` does not
            ("1.0-1", "1.0.1", -1),
            ("1.0.0.x1", "1.0.0-x2", -1),
            ("1.0+build1", "1.0", 1),  # no build metadata in Maven
            ("1:2.0", "2.0", -1),  # no epoch either
            ("18446744073709551616", "18446744073709551617", -1),
        ],
    )
    def test_comparable_version_semantics(self, a, b, expected):
        assert anyver.compare(a, b, ecosystem="maven") == expected

    @pytest.mark.parametrize(
        "a,b",
        [("1.0-1", "1.0.0-1"), ("1-a1", "1-alpha-1"), ("1.01", "1.1"), ("1.0-ga", "1")],
    )
    def test_hash_contract_holds_for_equal_versions(self, a, b):
        va, vb = Version(a, ecosystem="maven"), Version(b, ecosystem="maven")
        assert va == vb
        assert hash(va) == hash(vb)
        assert len({va, vb}) == 1

    @pytest.mark.parametrize("version", ["1.0.0", "5.10.0-M1", "2.6.7.1", "1.0-jre"])
    def test_equality_is_scoped_to_ecosystem(self, version):
        maven, generic = Version(version, ecosystem="maven"), Version(version)
        assert maven != generic
        assert len({maven, generic}) == 2

    def test_upstream_ordering_cycle_is_preserved(self):
        # Frozen from Apache maven-artifact 3.10.0, checked by the live oracle
        # below when ANYVER_MAVEN_ARTIFACT_JAR is supplied. compare() keeps the
        # cycle. sort_key() is a total order and flips only the qualifier/list edge.
        pairs = [
            ("1-foo.sp-0", "1-foo-alpha"),
            ("1-foo-alpha", "1-foo"),
            ("1-foo", "1-foo.sp-0"),
        ]
        for a, b in pairs:
            left, right = Version(a, ecosystem="maven"), Version(b, ecosystem="maven")
            assert anyver.compare(a, b, ecosystem="maven") == -1
            assert left.compare(right) == -1
            assert left < right
            assert right > left
        order = ["1-foo-alpha", "1-foo", "1-foo.sp-0"]
        keyed = sorted(order, key=lambda s: Version(s, ecosystem="maven").sort_key())
        assert keyed == order
        sp = Version("1-foo.sp-0", ecosystem="maven")
        alpha = Version("1-foo-alpha", ecosystem="maven")
        assert sp < alpha
        assert sp.sort_key() > alpha.sort_key()

    def test_maven_sort_key_matches_ordinary_order_and_equality(self):
        chain = [
            "1.0-alpha-1",
            "1.0-beta-1",
            "1.0-rc-1",
            "1.0-SNAPSHOT",
            "1.0",
            "1.0-sp-1",
            "1.0-jre",
            "1.0.1",
        ]
        keyed = sorted(chain, key=lambda s: Version(s, ecosystem="maven").sort_key())
        assert keyed == anyver.sort_versions(chain, ecosystem="maven")
        assert (
            Version("1-1", ecosystem="maven").sort_key()
            < Version("1.1", ecosystem="maven").sort_key()
        )
        equals = ["1", "1.0", "1.0.0", "1.0-final", "1-a1", "1-alpha-1"]
        keys = [Version(s, ecosystem="maven").sort_key() for s in equals]
        assert keys[0] == keys[1] == keys[2] == keys[3]
        assert keys[4] == keys[5]
        assert keys[0] != keys[4]

    def test_deep_nesting_is_rejected_not_flattened(self):
        with pytest.raises(ValueError, match="nests more than"):
            anyver.compare("-".join(["1"] * 5000), "1", ecosystem="maven")

    def test_non_ascii_numeral_is_rejected(self):
        # Maven reads `1.٢` as `1.2`; the ASCII tokenizer cannot, so it refuses.
        with pytest.raises(ValueError, match="non-ASCII numeral"):
            anyver.compare("1.٢", "1.2", ecosystem="maven")


class TestPep440HashContract:
    def test_equal_spellings_hash_equal(self):
        a, b = Version("1.0a1", ecosystem="pep440"), Version("1.0alpha1", ecosystem="pep440")
        assert a == b
        assert hash(a) == hash(b)


class TestNativeSortKeys:
    @pytest.mark.parametrize(
        "ecosystem,versions",
        [
            (
                "debian",
                [
                    "1.0~rc1",
                    "1.0",
                    "1.0-0",
                    "1.0-00",
                    "1.0-1",
                    "1.0-1+deb12u1",
                    "1.0+deb12u1",
                    "1.0.1",
                    "1.00.01",
                    "0:1.0-1",
                    "1:0.1-1",
                    "1a",
                    "1a0b",
                    "1ab",
                    "1a0~",
                    "1a~",
                    "1a0.0~",
                    "1.0A",
                    "1.0a",
                    "1.0é",
                    "1.0+",
                    "1.0.",
                    "1.0-99999999999999999999999999",
                    "1.0-100000000000000000000000000",
                ],
            ),
            (
                "rpm",
                [
                    "1.0~rc1",
                    "1.0",
                    "1.0^git1",
                    "1.0.1",
                    "1.0+",
                    "1.0.",
                    "1.0é",
                    "1.0+a",
                    "1.0.a",
                    "1.0A",
                    "1.0a",
                    "1.01",
                    "1.1",
                    "1.0-0",
                    "1.0-00",
                    "1.0-1.el9",
                    "1.0-2.el9",
                    "1:0.1-1",
                    "0:1.0-1",
                    "1.0-99999999999999999999999999",
                    "1.0-100000000000000000000000000",
                ],
            ),
        ],
    )
    def test_all_pairs_match_native_ordering(self, ecosystem, versions):
        objects = [Version(s, ecosystem=ecosystem) for s in versions]
        keys = [v.sort_key() for v in objects]
        for i, a in enumerate(objects):
            for j, b in enumerate(objects):
                key_order = (keys[i] > keys[j]) - (keys[i] < keys[j])
                assert key_order == a.compare(b), (ecosystem, versions[i], versions[j])
                assert (a == b) == (keys[i] == keys[j])
                if a == b:
                    assert hash(a) == hash(b)
        assert sorted(
            versions, key=lambda s: Version(s, ecosystem=ecosystem).sort_key()
        ) == anyver.sort_versions(versions, ecosystem=ecosystem)

    @pytest.mark.parametrize("ecosystem", ["debian", "rpm"])
    def test_keys_are_plain_exportable_tuples(self, ecosystem):
        import json

        key = Version("1:1.0~rc1-2", ecosystem=ecosystem).sort_key()
        assert type(key) is tuple
        assert all(type(part) is tuple and len(part) == 3 for part in key)
        assert all(
            type(rank) is int and type(number) is int and type(text) is str
            for rank, number, text in key
        )
        assert json.loads(json.dumps(key)) == [list(part) for part in key]


def test_maven_against_reference_artifact(tmp_path):
    """Opt-in differential check against a local Maven JAR; never downloads."""
    import os
    import random
    import shutil
    import subprocess
    from itertools import product
    from pathlib import Path

    jar = os.environ.get("ANYVER_MAVEN_ARTIFACT_JAR")
    if not jar:
        pytest.skip("set ANYVER_MAVEN_ARTIFACT_JAR to run the Apache Maven reference check")
    jar = Path(jar).resolve(strict=True)
    java, javac = shutil.which("java"), shutil.which("javac")
    assert java and javac, "a JDK is required when ANYVER_MAVEN_ARTIFACT_JAR is set"
    oracle = Path(__file__).parent / "fixtures" / "MavenOracle.java"
    subprocess.run(
        [javac, "-encoding", "UTF-8", "-cp", str(jar), "-d", str(tmp_path), str(oracle)],
        check=True,
        capture_output=True,
        text=True,
        timeout=30,
    )
    versions = {"1-foo.sp-0", "1-foo-alpha", "1-foo", "1.0", "1.0.0", "1a1", "1-alpha-1"}
    for prefix, suffix in product(
        ["1", "1.0", "1-foo", "1-foo.sp", "1-alpha", "1-0"],
        [
            "",
            "-0",
            ".0",
            "-alpha",
            "-sp",
            ".sp-0",
            "-foo",
            ".foo-0",
            "-alpha-1",
            ".1",
            "-1",
            "+build1",
            "-😀",
            "-\ue000",
        ],
    ):
        versions.add(prefix + suffix)
    rng = random.Random(47291)
    tokens = [
        "0",
        "01",
        "99999999999999999999999999",
        "alpha",
        "rc",
        "sp",
        "foo",
        "ga",
        ".",
        "-",
        "😀",
        "\ue000",
    ]
    versions.update("1" + "".join(rng.choices(tokens, k=rng.randrange(1, 9))) for _ in range(96))
    pairs = list(product(sorted(versions), repeat=2))
    reference = subprocess.run(
        [java, "-cp", os.pathsep.join([str(tmp_path), str(jar)]), "MavenOracle"],
        input="".join(a + "\t" + b + "\n" for a, b in pairs),
        text=True,
        encoding="utf-8",
        capture_output=True,
        check=True,
        timeout=30,
    )
    expected = reference.stdout.splitlines()
    assert len(expected) == len(pairs)
    actual = anyver.batch_compare(pairs, ecosystem="maven")
    for (a, b), result, upstream in zip(pairs, actual, expected, strict=True):
        assert result == int(upstream), (a, b, result, upstream)
    print(f"Maven reference parity: {len(versions)} versions, {len(pairs)} pairwise comparisons")
