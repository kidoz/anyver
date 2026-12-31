# Changelog 

## [2.3.1] - 2026-12-31

Patch release fixing range intersections, OSV events that share a version,
`ecosystem="auto"` fallback, PEP 440 metadata and version bumping.

### Fixed
- Group OSV events at equal precedence, including duplicate events and
  aliases. Single-version and adjacent windows are independent of input
  order: an existing window closes before a new one opens at a shared
  boundary, an introduction with `last_affected` there covers just that
  version, and one with `fixed` covers nothing.
- Preserve every native Arch, RubyGems and Maven range predicate instead of
  reducing a conjunction to its two strongest endpoints. Intersections search
  for a common witness under each native order: an Arch version without a
  package release matches every release of its upstream version (`1.0`
  satisfies both `==1.0-1` and `==1.0-2`), RubyGems canonical equality can be
  satisfied by an alias spelling such as `1.0.b`, and Maven compares item
  prefixes. A witness can therefore differ from either bound.
- Check range intersections against ecosystem minimum versions (NuGet, JDK,
  PEP 440, CPAN, CRAN and Android) and discrete successors (NuGet, JDK,
  Bitnami, Alpine and Homebrew). Reject comparison operators inside interval
  bounds such as `[1.0,<<2.0)`.
- Apply the same automatic parsing fallback to strings and `Version` objects:
  when the detected ecosystem's parser rejects a value, `ecosystem="auto"`
  uses the generic order. Comparison selects the ecosystem from the left
  operand, batch comparison per pair, and collection helpers from the first
  item; a `Version` supplies its stored ecosystem and later operands must
  parse under that ecosystem.
- Build PEP 440 metadata from the PEP 440 parser instead of the generic view.
  Postrelease counters no longer appear in release fields, so `1.2-3` and
  `1.2.post3` both report release `(1, 2)` and patch 0; `segments()` keeps
  written qualifier names (`1.0.rev2.dev` → `(1, 0, "rev", 2, "dev")`) and
  omits absent counters.
- Ignore numbers that belong to a qualifier when reading release components
  for bumping. Missing release components are padded with zeros:
  `next_stable("1-rc.2")` returns `"1.0.0"`, `bump_patch("1-rc.2")` returns
  `"1.0.1"`, and `bump_prerelease("1-rc.2", "rc")` returns `"1.0.0-rc.3"`.

### Performance and verification
- Borrow parsed objects and string views for comparisons, sorting, batch
  comparison and selection. Stream `min_version`, `max_version`,
  `latest_stable` and `stable_versions` over their iterables, and release the
  GIL for sorts of 256 or more versions and full chunks of 256 comparison
  pairs.
- Require CI on the packaged commit and a matching release tag for publication.
  Manual package builds no longer publish. CI also builds the docs with
  warnings denied and upgrades pip before the advisory audit.

### Packaging
- Rust dependencies refreshed: `autocfg` 1.5.2, `cc` 1.16.0, `libc` 0.2.192,
  `proc-macro2` 1.0.113, `serde_json` 1.0.158, and `syn` 3.0.14.
- Python tooling floor raised to ruff 0.17.8 and maturin 1.17; maturin is
  pinned to 1.17.3 in CI and release builds.

### Compatibility
- The public Python signatures and supported interpreter versions are unchanged.
  Recheck cached range and advisory decisions at shared boundaries. Recompute
  exported release fields for implicit PEP 440 postreleases such as `1.2-3`.

## [2.3.0] - 2026-12-12

This release adds compiled version ranges and expands OSV coverage. It also
changes validation and matching for malformed ranges and advisory records.

### Added
- `VersionRange(range, ecosystem)` compiles reusable bounds for `contains()`,
  Python membership tests and `intersects()`.
- `ecosystem="android"` orders Android security-bulletin versions, which a
  bulletin writes as `<branch>:<security patch level>` (`15:2026-06-01`). The
  branch orders first and the patch level only within it, so the colon is not
  an epoch; a bare `15` equals `15:0`.
- `ecosystem="bitnami"` orders Bitnami image tags by application version and
  then rebuild revision, so `6.4.3-debian-12-r10` follows `6.4.3` instead of
  preceding it as a SemVer pre-release would.
- `osv_ecosystem()` and `osv_affected()` resolve layered OSV ecosystems
  through the one they name, because a hardened rebuild orders its versions
  like the distro it is built on: `TuxCare:Ubuntu:18.04`, `Root:Debian:12`
  and bare `Echo` use the Debian order; `TuxCare:CentOS:8.4`, `TuxCare:RHEL:7`
  and `Azure Linux:3` the RPM order; `Root:Alpine:3.21`,
  `Docker Hardened Images:Alpine:3.23`, `CleanStart` and `BellSoft Hardened
  Containers` the Alpine order. `GitHub Actions` and `Linux` use the generic
  order, `Kubernetes` orders like `Go`, `GHC` like Hackage, and `opam` like
  Debian.
- An Android event written without a branch (`:0` → `:2026-08-05`) covers
  every branch.
- `Android` and `Bitnami` are recognised as OSV ecosystems. A Bitnami record
  is matched against the application version of the queried image tag.

### Fixed
- Validate every range branch up front. Check discrete SemVer and Hackage
  intersections for an admissible version. Use total ordering for VERS and
  OSV timelines in Maven, RubyGems and Arch modes.
- Generic comparisons use the same input for a version object and its raw text.
  Android metadata now reports epoch zero and includes the branch in its segments.
- Match bare Android branches against kernel windows and preserve exact
  Bitnami tags when checking explicitly listed OSV versions.

### Security
- Bound OSV inputs and ecosystem nesting, sort events in stable order and
  evaluate limits separately to avoid multiplying windows by limits.
- Pin CI actions, audit dependencies, test Rust 1.93 and smoke-test each
  release wheel before publication.

### PURL
- `parse_purl()` and `purl_ecosystem()` resolve `pkg:hackage/…` to `hackage`,
  as `vers:hackage/` already did, and further resolve `alpm` to `arch`, `opam`
  to `debian`, `vscode-extension` to `semver`, `cocoapods` and `otp` to
  `generic`, and `bitnami` to `bitnami`.

### Packaging
- Rust dependencies refreshed within their declared ranges: `cc` 1.14.0,
  `serde`/`serde_core`/`serde_derive` 1.0.230, `serde_json` 1.0.157,
  `anstyle` 1.0.15, `find-msvc-tools` 0.1.18, `memchr` 2.8.4, and
  `zerocopy`/`zerocopy-derive` 0.8.66.
- Python tooling floor raised to ruff 0.17.7; maturin 1.16.0, pytest 9.2.0,
  pytest-benchmark 5.3.1, and pip-audit 2.10.1 remain current.

### Migration
- A range is compiled when constructed, so every branch is validated even when
  a wildcard or an earlier OR branch would match the query. Malformed bounds
  that were previously ignored now raise `ValueError`.
- `intersects()` checks the discrete SemVer and Hackage domains, so adjacent
  prerelease bounds such as `>1.0.0-alpha` and `<1.0.0-alpha.0` no longer
  report an overlap.
- VERS containment and OSV timeline evaluation use the same total order as
  `sort_key()` in Maven, RubyGems and Arch, so results no longer depend on the
  order of constraints or events. `compare()` keeps each ecosystem's native
  result.
- Comparing a `Version` object in generic mode uses the generic parse of its
  raw text, matching a comparison against that text directly. This can change
  results for objects constructed in another ecosystem.

## [2.2.1] - 2026-11-25

Patch release on top of v2.2.0 with dependency refreshes and documentation
corrections; no runtime behavior changes.

### Packaging
- Rust dependencies refreshed: `cc` 1.11.3, `clap`/`clap_builder` 4.6.10,
  `walkdir` 2.5.1, and `zerocopy`/`zerocopy-derive` 0.8.65.
- Python tooling floor raised to ruff 0.17.6; maturin 1.16.0, pytest 9.2.0,
  and pytest-benchmark 5.3.1 remain current.

### Fixed
- The README `to_dict()` example now shows the `ecosystem` field, and the
  automatic-detection rules describe the RubyGem prerelease rule exactly.

## [2.2.0] - 2026-11-25

Security-interoperability and range results change. Most visibly,
`osv_affected()` raises `ValueError` for an ecosystem it does not recognise
instead of silently comparing with the generic order, and stored keys change
for Alpine and for components wider than `u64`.

### Added
- `osv_ecosystem(name)` maps an OSV ecosystem name (`Debian:11`, `Go`) to the
  anyver ecosystem that orders its versions, raising `ValueError` for an
  unknown name.
- npm ranges accept a bare complete version as an exact match, a bare partial
  one as an x-range, `=` as plain equality, and hyphen ranges (`1.2.3 - 2.3.4`).
- Wildcards work at any depth (`1.2.3.*`, `1.2.3.4.x`), keep an epoch
  (`==1!1.2.*`, `1:2.x`), and accept a `v` prefix (`v1.2.x`).
- `Haskell Hackage` is recognised as an OSV ecosystem.

### Changed
- `osv_affected()` raises `ValueError` for an unrecognised ecosystem instead
  of silently falling back to the generic comparator. `SEMVER` and `GIT`
  ranges and exact `versions` matches never need the ecosystem; pass
  `ecosystem="generic"` to keep the generic comparison.
- OSV events are ordered by version before evaluation, Go records compare as
  SemVer, and `versions` entries match any spelling the ecosystem compares
  equal. `limit` events keep gating the whole range.
- PEP 440 prefix matching (`==1.2.*`) includes the pre- and development
  releases of `1.2` itself.
- `build_purl()` percent-encodes characters that would change the purl
  structure, including `#` in a subpath, and validates the type.
- A component wider than `u64` keeps its exact value in the generic modes and
  in Alpine instead of saturating or wrapping around; `major`, `minor`,
  `patch`, `segments()` and `release()` return it as a Python `int`, and the
  bump helpers raise `ValueError` for it. Stored keys change for Alpine and
  for such components: regenerate persisted `sort_key()` values.
- `Version.__hash__` is randomized per process, like Python's string hashes;
  persist `sort_key()` instead of a hash.

### Fixed
- A comparison operator inside a range version (`>>1.0`, `>=1.0 <<2.0`) raises
  `ValueError` instead of being compared as text.
- Error messages that quote an input are capped at 400 characters.

## [2.1.0] - 2026-11-18

Minor release: Hackage/Cabal and Java 9+ JDK runtime versions join the
ecosystem matrix, NuGet, RubyGems, Alpine, Arch, CPAN, and Homebrew gain
dedicated ordering, and Debian, Docker, and CRAN reject malformed inputs
previously accepted. Several ordering and validation results change; regenerate
persisted sort keys for the corrected modes.

### Added
- Hackage/Cabal package versions (`hackage`/`cabal`): dotted unsigned 64-bit
  components with significant trailing zeros.
- Java 9+ JDK runtime versions (`jdk`/`openjdk`/`java-runtime`), ordered like
  `Runtime.Version.compareTo`, including numeric build numbers and
  case-sensitive optional build information.
- SemVer accepts arbitrary-length numeric prerelease identifiers and compares
  them numerically.

### Changed
- NuGet uses `VersionComparer.VersionRelease` precedence: case-insensitive
  prerelease labels and ignored build metadata.
- RubyGems uses `Gem::Version#<=>` ordering. Collection helpers use a portable
  total-order key; pairwise comparison keeps the native behavior.
- Alpine follows apk-tools 3 ordering, including commit suffixes and package
  revisions. Arch follows pacman `vercmp` and uses a total-order key in the
  collection helpers.
- CPAN normalizes decimal and dotted forms and treats underscore developer
  releases as prereleases.
- Homebrew orders formula revisions after the upstream version.
- SemVer and PEP 440 stability flags now agree with their native parsers, and
  Maven collection sorting and selection use the portable total-order key.
- Stored keys change for NuGet, RubyGems, Alpine, Arch, CPAN, and Homebrew;
  regenerate persisted `sort_key()` values for those modes.

### Fixed
- Exact range matching no longer treats `.x` in a SemVer suffix as a wildcard.
  PEP 440 compatible-release (`~=`) bounds follow PEP 440, and npm
  intersections require a version admitted by both branches.
- OSV `limit` events apply to the whole range, and any listed limit admits the
  version.
- Debian rejects malformed epochs, empty revisions, and whitespace; Docker
  validates tag syntax; CRAN requires at least one separator and numeric
  components within `u64`.
- Bumping a component beyond `u64::MAX` raises `ValueError`.

### Packaging
- Refreshed `Cargo.lock`, raised the Python tool floors (maturin 1.16,
  pytest 9.2, pytest-benchmark 5.3.1, ruff 0.17.5), pinned the publish
  workflow actions to commit SHAs, and excluded local agents-update archives
  from the sdist.

## [2.0.0] - 2026-10-18

Major release: changes to stable `Version` operators, comparison results,
`sort_key()` availability, and `satisfies()` behavior require migration from
1.2.0. The additive Python and security-interoperability work ships alongside
those breaking changes.

### Added
- Python 3.15 is tested in CI and declared in the PyPI classifiers. The
  `abi3-py311` wheel already covers it; no new artifacts are published.
- `pypi` is accepted as an alias for the `pep440` ecosystem.
- `VersionLike` is available at runtime, and `Version.__iter__` implements the
  declared sequence protocol.
- All six batch helpers accept iterators: `sort_versions`, `batch_compare`,
  `min_version`, `max_version`, `stable_versions`, and `latest_stable`.

### Changed (breaking)
- `Version` equality now requires matching ecosystems and another `Version`.
  Strings and other ecosystems are unequal; use `compare()` explicitly.
  Ordering objects from different ecosystems raises `TypeError`.
- Generic ordering normalizes numeric zeros before suffix tags and treats
  release aliases as transparent, removing comparison cycles.
- `sort_key()` now uses ecosystem-specific encodings with full-width numbers.
  Debian and RPM keys now reproduce their native comparators, including
  epochs, revisions, markers, and arbitrary-precision numeric runs. Regenerate
  persisted keys when upgrading. Maven `sort_key()` returns a total order for
  database sorting. It matches `compare()` for ordinary releases and
  qualifiers, and versions Maven considers equal share a key. A qualifier
  compared with a nested list can disagree with `compare()`. That rule is what
  makes `ComparableVersion` cyclic, verified against maven-artifact 3.10.0:
  `compare()` gives `1-foo.sp-0 < 1-foo-alpha < 1-foo < 1-foo.sp-0`, while the
  key sorts `1-foo-alpha < 1-foo < 1-foo.sp-0`. `compare()` keeps the native
  cycle.
- PEP 440 public and local comparison results change to follow normalized
  release, pre/post/dev, and local components. For example, `1.0rc1` now equals
  `1.0.0rc1`, and `1.0-1` equals `1.0.post1`.
- `satisfies()` rejects empty ranges instead of matching every version, applies
  npm prerelease admission per branch, preserves caret/tilde prerelease bounds,
  and uses release precision for pessimistic `~>` bounds. Use `*` for an
  unconstrained range and explicitly admit npm prereleases on the same core
  version tuple.

### Fixed
- OSV `SEMVER` ranges always use strict SemVer, independently of package
  ecosystem and explicit ecosystem overrides. OSV npm windows use direct
  interval ordering, without npm range prerelease admission rules.
- VERS constraints are order independent at coincident bounds; matching
  exclusions override matching equalities. `build_vers()` accepts whitespace
  separators, validates bounds, and rejects shorthand.
- PEP 440 parsing validates the entire grammar and compares normalized release,
  pre/post/dev, and local components. Implicit post releases and release zeros
  normalize correctly; alphanumeric local components remain intact.
- Strict SemVer validates build metadata, while continuing to ignore it in
  ordering. Hashes respect each ecosystem's equality, including RPM separators.
- Caret/tilde retain prerelease lower bounds; npm prerelease admission applies
  per branch; pessimistic `~>` respects release precision. Range increments
  raise errors instead of overflowing at `u64::MAX`.
- `osv_affected()` no longer collapses an OSV range's events into a single
  interval. An OSV range is an event timeline: `introduced` opens a window and
  `fixed`/`last_affected` closes it, and one range routinely carries several
  pairs. Folding them kept only the last window, so a record with events
  `0 → 1.2.0, 2.0.0 → 2.3.0` reported every version below 1.2.0 as
  **unaffected**. Each pair is now its own window and a version matching any of
  them is affected.
- `osv_affected()` accepts OSV's ecosystem names. `PyPI` — the most common value
  in the OSV corpus — previously raised `ValueError`, as did every distro name
  carrying OSV's release suffix (`Debian:11`, `Alpine:v3.18`, `Ubuntu:22.04:LTS`).
  The suffix is now stripped, distro names map to the right comparator, and an
  unrecognised ecosystem falls back to the generic comparator instead of failing
  the whole record.
- `osv_affected()` skips `type: "GIT"` ranges, whose events are commit hashes.
  They were parsed as versions, which raised on strict ecosystems.
- An empty or whitespace-only range is now rejected. `satisfies("1.0", "")` and
  `vers_contains("vers:npm/", ...)` returned `True` for *every* version — the
  wrong direction to fail in for vulnerability matching. Use `*` to match
  everything. (The pre-existing "empty range" guard was unreachable.)
- `ranges_intersect()` no longer depends on clause order. Repeated bounds within
  a branch were last-write-wins, so `>=2.0,>=1.0` was read as `>=1.0` and
  reported a spurious overlap with `<1.5`. Bounds are now folded to the tightest
  one, and a `!=` that excludes a single-point overlap is honoured.
- Wildcards combined with an operator (`>=1.2.x`, `<=2.x`) parse instead of
  raising `invalid x-range`. The bound lands on the edge of the wildcarded
  window, matching npm: `>1.2.x` is `>=1.3.0`, `<=1.2.x` is `<1.3.0`.
- `Version.__eq__` returns `False` for all strings, including invalid version
  strings, instead of parsing them or raising `ValueError`. Ordering
  comparisons (`<`, `>`, …) against an unparseable string still raise.
- Removed an unreachable clause in ecosystem auto-detection: the Conda check
  re-tested `.post`/`.dev`, which the PEP 440 check above it had already
  claimed. Detection results are unchanged.

### Changed
- Upgraded PyO3 0.29 → 0.30.1, retaining `abi3-py311`: one wheel per platform
  covers CPython 3.11 through 3.15. PyO3's Rust 1.85 minimum is below this
  crate's unchanged Rust 1.93 floor.
- `vers:` strings now follow the PURL-spec VERS grammar. Constraints are
  separated by `|` (a canonical string such as `vers:npm/>=2.0.0|<5.0.0`
  previously failed to parse) and evaluated as a *set* rather than a
  conjunction, so `vers:npm/1.2.3|>=2.0.0|<5.0.0` matches 1.2.3 as well as
  `[2.0.0, 5.0.0)`. `,` and whitespace are still accepted on input.
- `build_vers()` emits the VERS versioning scheme, which is the PURL type:
  `build_vers("pep440", ...)` and `build_vers("pypi", ...)` both produce
  `vers:pypi/...` where the former produced the unparseable `vers:pep440/...`.
  Output is joined with `|`. `build_vers()` now rejects npm/cargo shorthand
  (`^1.2.3`, `~1.2`), which has no VERS equivalent and was previously copied
  into the output verbatim; use `satisfies()` for that syntax.

The interop helpers `build_vers`, `vers_contains`, `osv_affected`,
`range_contains`, and `ranges_intersect` are not in the README's stable list.
Their fixes ship in 2.0.0 alongside the stable API changes above; they do not
make this release eligible for a minor version bump.

## [1.2.0] - 2026-07-26

Minor release: `ecosystem="maven"` becomes an exact port of Apache Maven's
`ComparableVersion`, and `hash(Version(...))` now holds the Python hash
contract for ecosystems whose comparator equates versions the generic parse
keeps apart. Maven ordering changes are called out under Changed — most
visibly, unknown qualifiers now sort above the release (`1.0-jre > 1.0`), as
Maven specifies.

### Changed
- `ecosystem="maven"` (`mvn`) now uses a dedicated port of Apache Maven's
  `ComparableVersion` instead of the generic segment comparator. Verified
  against maven-artifact 3.9.16 by exhaustive differential testing (over
  690,000 all-pairs comparisons across six fuzz-generated corpora, zero
  divergences). Behavior changes,
  all of them toward Maven's documented version order:
  - Unknown qualifiers now sort **above** the release and above `sp`, and
    lexically among themselves: `1.0-jre > 1.0`, `1.0-foo > 1.0-sp-1`. The
    generic comparator sorts them below the release, which is unchanged for
    every other ecosystem.
  - `a`/`b`/`m` expand to `alpha`/`beta`/`milestone` only when directly
    followed by a digit (`1-m3` == `1-milestone-3`); bare `1.0-a` is now the
    unknown qualifier `a`, not alpha. `c`, `pre`, `preview`, `p`, `patch`,
    `post` and `dev` are likewise unknown qualifiers to Maven.
  - `-` opens a nested list where `.` does not, so `1.0-1 < 1.0.1` and
    `1-1 < 1.1`, and a qualifier running into digits nests the same way
    (`1.0.0.x1 < 1.0.0-x2`).
  - `+` and `:` are ordinary qualifier text in Maven mode — no build-metadata
    stripping (`1.0+build1 > 1.0`) and no epoch (`1:2.0 < 2.0`).
  - Numeric items are arbitrary-precision, so values wider than `u64` no
    longer collapse to equal.

  `ecosystem="generic"` and Maven-flavoured autodetection are unaffected.
  `Version.sort_key()` still uses the generic encoding, so sort Maven versions
  with `anyver.sort_versions(..., ecosystem="maven")` when exact Maven order
  matters (same documented caveat as Debian/RPM).

  Two inputs are rejected rather than ordered differently from Maven:
  - versions nesting more than 256 levels deep (`1-1-1-…`), which would
    otherwise need unbounded recursion to compare;
  - versions containing non-ASCII numerals, which Java reads numerically
    (Maven compares `1.٢` equal to `1.2`).

### Fixed
- `hash(Version(...))` now satisfies the hash contract for ecosystems whose
  comparator equates versions the generic parse keeps apart:
  - Maven versions hash their canonical form, so `1.0-1`/`1.0.0-1` and
    `1-a1`/`1-alpha-1` — equal under Maven — no longer land in a set twice.
  - Known tags hash by weight rather than spelling, fixing PEP 440 `1.0a1` vs
    `1.0alpha1` and generic `1.0-a` vs `1.0-alpha`, which compared equal but
    hashed differently.
  - Release aliases (`final`/`ga`/`release`) are transparent to the hash, and
    `__hash__` now shares its segment canonicalization with `sort_key()`.

  Hash equality is guaranteed within an ecosystem. Across ecosystems it holds
  for versions that parse the same way in both (verified over a realistic Maven
  corpus); it cannot hold universally, because cross-ecosystem `==` falls back
  to generic comparison and the two equality relations genuinely differ.

## [1.1.0] - 2026-06-27

Additive minor release: version range helpers, security-interoperability
utilities (PURL/VERS/OSV), 13 additional ecosystem modes, and correctness
fixes for Go and PEP 440 local versions. One behavior change is called out
under Fixed (Go now rejects input without a lowercase `v` prefix).

### Added
- Ecosystem-aware version range helpers:
  - `anyver.range_contains(version, range, ecosystem="generic")` — whether a
    version falls inside a range.
  - `anyver.ranges_intersect(left, right, ecosystem="generic")` — whether two
    ranges share at least one version.
  - Range syntax covers comma-AND, OR via `||`, npm/Cargo caret (`^1.2.3`) and
    tilde (`~1.2`) ranges, x-ranges (`1.2.x`), Maven/NuGet interval notation
    (`[1.0.0,2.0.0)`), and Terraform-style `~>`.
- Security-interoperability helpers:
  - `anyver.parse_purl(purl)`, `anyver.build_purl(type, name, version, ...)`,
    and `anyver.purl_ecosystem(purl)` for package-url (PURL) strings.
  - `anyver.build_vers(ecosystem, range)` and `anyver.vers_contains(vers, version)`
    for VERS-style version ranges.
  - `anyver.osv_affected(version, affected, ecosystem=None)` for OSV-shaped
    affected-range records.
- 13 additional ecosystem modes: Conda/mamba, Arch/pacman, Gentoo/Portage,
  R/CRAN, Spack, Dart/pub/Flutter, Julia, Terraform/OpenTofu, Helm, CPAN/Perl,
  Nix/nixpkgs, Homebrew/brew, and FreeBSD pkg (with their common aliases).

### Changed
- Upgraded PyO3 0.28 → 0.29 (still `abi3-py311`: one wheel per platform covers
  CPython 3.11, 3.12, 3.13, and 3.14+). No public API change.
- Upgraded the Criterion benchmark harness 0.7 → 0.8 (development only).
- New ecosystem modes start with input validation plus generic or
  SemVer-compatible ordering; the fully native comparators remain Debian/dpkg,
  RPM, the strict SemVer family, and PEP 440 local-version handling.

### Fixed
- **Go modules now require the mandatory lowercase `v` prefix.** `compare(...,
  ecosystem="go")` rejects inputs like `1.0.0` and `V1.0.0` that the strict
  SemVer path previously accepted by silently stripping the prefix. This is a
  behavior change for callers that passed non-`v` Go versions.
- `Version.sort_key()` now encodes the PEP 440 `+LOCAL` label, so it stays
  isomorphic with `compare()` for the version's ecosystem (`1.0+abc` sorts
  above `1.0`). Local-label segments use a neutral weight, so a local
  component such as `dev` is not misread as a pre-release tag.

## [1.0.0] - 2026-04-20

First stable release. The public API described in `README.md` and the
type stubs in `python/anyver/__init__.pyi` is now covered by SemVer
guarantees — see the "Stability & Versioning" section of the README for
the exact surface.

### Added
- `Version == str` and all rich comparisons now accept a plain string on the
  right-hand side (`Version("1.0") == "1.0.0"`). Comparing against unrelated
  types returns `NotImplemented` for `==`/`!=` instead of raising.
- Pickle and `copy.deepcopy` support via `__reduce__`, preserving both `raw`
  and the detected/assigned ecosystem.
- `Version.parse(s, ecosystem=...)` classmethod (raises) and
  `Version.try_parse(s, ecosystem=...)` staticmethod (returns `None`).
- `Version.from_dict(d)` classmethod reconstructs a `Version` from the dict
  produced by `to_dict()`. `to_dict()` now also emits an `"ecosystem"` key.
- `anyver.bump_prerelease(version, tag="alpha")` — increments the prerelease
  counter or starts a new `-{tag}.0`.
- `anyver.next_stable(version)` — strips prerelease/build metadata.
- `anyver.satisfies` now understands npm-style shorthand:
  - caret ranges (`^1.2.3`) with 0-version semantics
  - tilde ranges (`~1.2.3`, `~1.2`, `~1`)
  - x-ranges (`1.2.x`, `1.x`, `*`)
  - OR branches via `||`
- Type stubs (`anyver/__init__.pyi`) and `py.typed` marker are now shipped
  with every wheel, making the library fully typed for mypy/Pyright.

### Changed
- Switched to a mixed Python + Rust maturin layout. The compiled extension
  is now `anyver._anyver`; `anyver` itself is a Python package that
  re-exports the public API. Existing imports (`from anyver import Version`)
  continue to work unchanged.
- `Version.to_dict()` now includes the `"ecosystem"` key.
- The PyO3 extension is now built against the `abi3-py311` stable ABI, so a
  single wheel per platform covers every supported Python version (3.11+).

### Fixed
- PEP 440 local versions now compare correctly: `1.0+abc > 1.0` and
  `1.0+a < 1.0+b` per the PEP 440 spec. Previously the comparator routed
  PEP 440 through the generic strategy, which silently dropped the
  `+LOCAL` suffix and reported `1.0+abc == 1.0`.
- Maven release-alias qualifiers `final`, `ga`, and `release` now compare
  equal to the bare release (so `1.0-final == 1.0 < 1.0-sp-1`). These were
  previously treated as unknown pre-release text and sorted below the
  release. The alias set is also honored by the generic strategy, so
  `Version("1.0-final") == Version("1.0")` holds everywhere.

## [0.2.0] - 2026-04

### Added
- Per-ecosystem comparison strategies (semver strict, Debian `verrevcmp`,
  RPM `rpmvercmp`, PEP 440, Ruby, Maven, Go, NuGet, Composer, crates,
  Hex, Swift, CalVer, Alpine, Docker).
- `ecosystem="auto"` autodetection with explicit precedence rules.
- `satisfies`, `stable_versions`, `latest_stable`, `bump_major/minor/patch`.
- `Version.sort_key()` DB-friendly tuple encoding isomorphic to `compare`.
- Rust criterion benchmarks and Python pytest-benchmark suites.

## [0.1.0] - Initial release

- Core `Version` class with generic parser + comparator.
- Module-level `compare`, `sort_versions`, `batch_compare`,
  `min_version`/`max_version`, boolean helpers.
- `compare_semver_strict` for strict SemVer 2.0.0 ordering.
