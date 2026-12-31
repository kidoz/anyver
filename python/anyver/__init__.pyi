"""Type stubs for anyver."""

from collections.abc import Iterable, Iterator
from typing import Any, Union

__version__: str

VersionLike = Union["Version", str]
"""Any value accepted where a version is expected: a Version object or a str."""

class Version:
    """A parsed, comparable version string.

    Equality requires another Version with the same ecosystem and follows
    that ecosystem's comparator. Strings and other ecosystems are unequal;
    use compare() for explicit version comparison. Hashable in sets and dicts.
    Ordering Version objects from different ecosystems raises TypeError.
    """

    def __init__(self, version: str, ecosystem: str = "auto") -> None: ...

    # --- Classmethods / alternative constructors ---
    @classmethod
    def parse(cls, version: str, ecosystem: str = "auto") -> Version:
        """Parse a version string. Raises ValueError for invalid input under
        a non-generic ecosystem."""
    @staticmethod
    def try_parse(version: str, ecosystem: str = "auto") -> Version | None:
        """Parse, returning None if invalid under the selected ecosystem.

        Generic parsing and auto's generic fallback remain permissive.
        """
    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> Version:
        """Reconstruct from the dict produced by `to_dict()`."""

    # --- Properties ---
    @property
    def raw(self) -> str: ...
    @property
    def ecosystem(self) -> str: ...
    @property
    def epoch(self) -> int: ...
    @property
    def build(self) -> str: ...
    @property
    def is_prerelease(self) -> bool: ...
    @property
    def is_postrelease(self) -> bool: ...
    @property
    def is_stable(self) -> bool: ...
    @property
    def count(self) -> int: ...
    @property
    def major(self) -> int: ...
    @property
    def minor(self) -> int: ...
    @property
    def patch(self) -> int: ...

    # --- Sequence protocol ---
    def __len__(self) -> int: ...
    def __getitem__(self, index: int) -> int | str: ...
    def __bool__(self) -> bool: ...
    def __iter__(self) -> Iterator[int | str]: ...

    # --- Comparison ---
    def __lt__(self, other: object) -> bool: ...
    def __le__(self, other: object) -> bool: ...
    def __eq__(self, other: object) -> bool: ...
    def __ne__(self, other: object) -> bool: ...
    def __gt__(self, other: object) -> bool: ...
    def __ge__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __reduce__(self) -> tuple[Any, tuple[str, str]]: ...

    # --- Methods ---
    def number_at(self, index: int) -> int: ...
    def segments(self) -> tuple[int | str, ...]: ...
    def release(self) -> tuple[int, ...]: ...
    def compare(self, other: VersionLike, ecosystem: str | None = ...) -> int: ...
    def to_dict(self) -> dict[str, Any]:
        """Structured representation including `raw`, `ecosystem`, `epoch`,
        `major`/`minor`/`patch`, `build`, and release-type flags."""
    def sort_key(self) -> tuple[tuple[int, int, str], ...]:
        """Tuple key for ordering versions within one ecosystem.

        Debian and RPM keys reproduce native comparison, including unbounded
        numeric runs, as do Alpine keys and the generic modes. Maven returns a
        total order: ordinary releases and qualifiers match compare(), but a
        qualifier compared with a nested list can disagree. compare() still
        preserves Maven's cycle, for example `1-foo.sp-0 < 1-foo-alpha`, while
        the key sorts `1-foo-alpha < 1-foo < 1-foo.sp-0`.
        RubyGems and Arch also use total-order keys when their native
        comparison rules give different ordering to versions that compare equal.
        """

# --- Module-level functions ---

def version(s: str, ecosystem: str = "auto") -> Version: ...
def compare(a: VersionLike, b: VersionLike, ecosystem: str = "generic") -> int: ...
def compare_semver_strict(a: str, b: str) -> int: ...
def sort_versions(
    versions: Iterable[VersionLike], ecosystem: str = "generic"
) -> list[VersionLike]: ...
def batch_compare(
    pairs: Iterable[tuple[VersionLike, VersionLike]], ecosystem: str = "generic"
) -> list[int]: ...
def max_version(versions: Iterable[VersionLike], ecosystem: str = "generic") -> VersionLike: ...
def min_version(versions: Iterable[VersionLike], ecosystem: str = "generic") -> VersionLike: ...
def stable_versions(
    versions: Iterable[VersionLike], ecosystem: str = "generic"
) -> list[VersionLike]: ...
def latest_stable(versions: Iterable[VersionLike], ecosystem: str = "generic") -> VersionLike: ...

# --- Boolean helpers (str-only for speed) ---
def gt(a: str, b: str, ecosystem: str = "generic") -> bool: ...
def ge(a: str, b: str, ecosystem: str = "generic") -> bool: ...
def gte(a: str, b: str, ecosystem: str = "generic") -> bool: ...
def lt(a: str, b: str, ecosystem: str = "generic") -> bool: ...
def le(a: str, b: str, ecosystem: str = "generic") -> bool: ...
def lte(a: str, b: str, ecosystem: str = "generic") -> bool: ...
def eq(a: str, b: str, ecosystem: str = "generic") -> bool: ...
def ne(a: str, b: str, ecosystem: str = "generic") -> bool: ...

# --- Constraint matching ---

class VersionRange:
    """A reusable range with all bounds validated at construction."""

    def __init__(self, range: str, ecosystem: str = "generic") -> None: ...
    @property
    def ecosystem(self) -> str: ...
    def contains(self, version: str) -> bool: ...
    def __contains__(self, version: str) -> bool: ...
    def intersects(self, other: VersionRange) -> bool:
        """Check for overlap. Different ecosystems raise ValueError."""

def satisfies(version: str, constraint: str, ecosystem: str = "generic") -> bool:
    """Check whether `version` satisfies `constraint`.

    Supports operators `>=`, `<=`, `>`, `<`, `==`, `!=`, combined with commas
    for AND and `||` for OR. Also supports npm-style shorthand: `^1.2.3`,
    `~1.2`, `1.2.x`, `*`. A wildcard may sit at any depth (`1.2.3.*`) and
    keeps an epoch (`==1!1.2.*`) and accepts a `v` prefix (`v1.2.x`). In npm
    mode a bare complete version is an exact match, a bare partial one is an
    x-range, `=` is plain equality, and `1.2.3 - 2.3.4` is a hyphen range. A
    comparison operator inside a version (`>>1.0`) raises `ValueError`.
    """

def range_contains(version: str, range: str, ecosystem: str = "generic") -> bool:
    """Return whether `version` is contained by an ecosystem range."""

def ranges_intersect(left: str, right: str, ecosystem: str = "generic") -> bool:
    """Return whether two ecosystem ranges share at least one version."""

# --- Security interop ---
def parse_purl(purl: str) -> dict[str, Any]:
    """Parse a package-url string into structured fields."""

def build_purl(
    package_type: str,
    name: str,
    version: str | None = None,
    namespace: str | None = None,
    qualifiers: str | None = None,
    subpath: str | None = None,
) -> str:
    """Join the components into a `pkg:` string.

    Characters that would change how the purl is split (`/`, `@`, `?`, `#` in
    a component or subpath, whitespace) are percent-encoded, so a name cannot
    inject a namespace, version, qualifier or subpath. `%` is left alone, so
    already-encoded input such as `%40scope` is not encoded twice. Raises
    `ValueError` for a missing name or a type that is not a purl type.
    """

def purl_ecosystem(purl: str) -> str | None:
    """The anyver ecosystem that orders a purl's versions, or `None`.

    A type that anyver serves with one of its modes resolves to it:
    `pkg:hackage/…` to `hackage`, `pkg:alpm/…` to `arch`, `pkg:opam/…` to
    `debian`, `pkg:vscode-extension/…` to `semver`, `pkg:cocoapods/…` and
    `pkg:otp/…` to `generic`, and `pkg:bitnami/…` to `bitnami`.
    """

def build_vers(ecosystem: str, range: str) -> str:
    """Build a canonical `vers:` range string.

    The versioning scheme is the PURL type, so `pep440` and `pypi` both emit
    `vers:pypi/...` and `alpine` emits `vers:apk/...`. Constraints are
    joined with `|`; `,` and whitespace are accepted on input. npm/cargo
    shorthand (`^1.2.3`, `~1.2`) is rejected — VERS has no equivalent. Raises
    `ValueError` on an empty range; pass `*` to match every version.
    """

def vers_contains(vers: str, version: str) -> bool:
    """Test a version against a `vers:` range.

    Constraints are a set, not a conjunction: `vers:npm/1.2.3|>=2.0.0|<5.0.0`
    contains 1.2.3 as well as everything in `[2.0.0, 5.0.0)`.
    """

def osv_ecosystem(name: str) -> str:
    """Map an OSV ecosystem name (`Debian:11`, `PyPI`, `Go`) to the anyver
    ecosystem that orders its versions. Raises `ValueError` for a name anyver
    does not recognise.

    A layered ecosystem resolves through the one it names, as a hardened
    rebuild orders its versions like the distro it is built on:
    `TuxCare:Ubuntu:18.04` to `debian`, `Root:Alpine:3.21` to `alpine`,
    `Root:PyPI` to `pep440`. A layered name without a nested ecosystem
    (`TuxCare`) raises `ValueError`.
    """

def osv_affected(version: str, affected: dict[str, Any], ecosystem: str | None = None) -> bool:
    """Test a version against an OSV `affected` entry.

    Each `introduced` → `fixed`/`last_affected` pair in a range is a separate
    affected window. Equal-precedence events are grouped. An introduction
    and close at the same version reopen an existing window or form a
    single-version (last_affected) or empty (fixed) window on their own. A
    `limit` gates the whole range: a version is affected only when it sorts
    before at least one listed limit. `type: "GIT"` ranges are skipped.
    When `ecosystem` is omitted it is read from
    `affected["package"]["ecosystem"]`, including OSV's release suffix
    (`Debian:11`). An ecosystem anyver does not recognise raises `ValueError`;
    pass `ecosystem="generic"` to compare with the generic comparator instead.

    Android versions are `<branch>:<security patch level>` (`15:2026-06-01`),
    and an event written without a branch (`:0` → `:2026-08-05`) covers every
    branch. A Bitnami record is matched against the application version of an
    image tag (`6.4.3-debian-12-r10` is 6.4.3).
    """

# --- Version bumping ---
def bump_major(version: str) -> str: ...
def bump_minor(version: str) -> str: ...
def bump_patch(version: str) -> str: ...
def bump_prerelease(version: str, tag: str = "alpha") -> str:
    """Increment the prerelease counter, or add `-{tag}.0` if absent."""

def next_stable(version: str) -> str:
    """Return the release form of a version, stripping any prerelease tag."""
