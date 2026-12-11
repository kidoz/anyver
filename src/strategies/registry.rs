//! Parse once per ecosystem and dispatch comparison on the parsed pair.

use crate::parser::{Ecosystem, ParsedVersion, parse_generic};
use std::cmp::Ordering;

use super::alpine::{AlpineVersion, parse_alpine};
use super::android::AndroidVersion;
use super::arch::{ArchVersion, parse_arch};
use super::bitnami::BitnamiVersion;
use super::cpan::{CpanVersion, parse_cpan};
use super::debian::{DebianVersion, cmp_debian, parse_debian};
use super::generic::{cmp_parsed, generic_sort_key};
use super::hackage::parse_hackage;
use super::homebrew::parse_homebrew;
use super::jdk::{JdkVersion, parse_jdk};
use super::maven::{MavenVersion, cmp_maven, parse_maven};
use super::nuget::{NugetVersion, parse_nuget};
use super::pep440::{Pep440Version, cmp_pep440, parse_pep440};
use super::rpm::{RpmVersion, cmp_rpm, parse_rpm};
use super::ruby::{RubyVersion, parse_ruby};
use super::semver::{SemVer, cmp_semver_strict, parse_semver_strict};
use super::validators::{
    validate_calver, validate_composer, validate_conda, validate_cran, validate_docker,
    validate_freebsd, validate_gentoo, validate_go, validate_maven, validate_nix, validate_spack,
    validate_terraform,
};

#[derive(Debug, Clone)]
pub(crate) enum ParsedRepr {
    Generic(ParsedVersion),
    Semver(SemVer),
    Debian(DebianVersion),
    Rpm(RpmVersion),
    Pep440(Pep440Version),
    Maven(MavenVersion),
    Hackage(Vec<u64>),
    Jdk(JdkVersion),
    Nuget(NugetVersion),
    Ruby(RubyVersion),
    Cpan(CpanVersion),
    Alpine(AlpineVersion),
    Arch(ArchVersion),
    Homebrew(super::SortKey),
    Android(AndroidVersion),
    Bitnami(BitnamiVersion),
}

impl ParsedRepr {
    pub(crate) fn version_view(&self, input: &str) -> ParsedVersion {
        match self {
            Self::Generic(parsed) => parsed.clone(),
            Self::Debian(_) => DebianVersion::version_view(input),
            Self::Android(parsed) => parsed.version_view(input),
            Self::Bitnami(parsed) => parsed.version_view(input),
            Self::Jdk(parsed) => parsed.version_view(input),
            Self::Nuget(parsed) => parsed.version_view(input),
            _ => parse_generic(input),
        }
    }

    pub(crate) fn release_flags(&self, generic: &ParsedVersion) -> (bool, bool) {
        match self {
            Self::Android(_) => (false, false),
            Self::Semver(v) => (v.pre.is_some(), false),
            Self::Pep440(v) => (v.is_prerelease, v.is_postrelease),
            Self::Jdk(v) => (v.is_prerelease(), false),
            Self::Nuget(v) => (v.is_prerelease(), false),
            Self::Ruby(v) => (v.is_prerelease, false),
            Self::Cpan(v) => (v.is_alpha, false),
            Self::Alpine(v) => (v.is_prerelease, v.is_postrelease),
            _ => (generic.is_prerelease, generic.is_postrelease),
        }
    }

    /// Tuple encoding shared by the portable sort key and Python hashing.
    pub(crate) fn sort_key(&self) -> super::SortKey {
        match self {
            Self::Pep440(p) => p.key().to_vec(),
            Self::Semver(v) => v.sort_key(),
            Self::Generic(p) => generic_sort_key(p),
            Self::Debian(v) => v.sort_key(),
            Self::Rpm(v) => v.sort_key(),
            Self::Maven(v) => v.sort_key(),
            Self::Hackage(v) => v.iter().map(|&part| (0, part, String::new())).collect(),
            Self::Jdk(v) => v.sort_key(),
            Self::Nuget(v) => v.key().clone(),
            Self::Ruby(v) => v.sort_key(),
            Self::Cpan(v) => v.sort_key(),
            Self::Alpine(v) => v.key.clone(),
            Self::Arch(v) => v.sort_key(),
            Self::Homebrew(key) => key.clone(),
            Self::Android(v) => v.sort_key(),
            Self::Bitnami(v) => v.sort_key(),
        }
    }

    /// Callers parse both operands with the same ecosystem.
    pub(crate) fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Generic(a), Self::Generic(b)) => cmp_parsed(a, b),
            (Self::Semver(a), Self::Semver(b)) => cmp_semver_strict(a, b),
            (Self::Debian(a), Self::Debian(b)) => cmp_debian(a, b),
            (Self::Rpm(a), Self::Rpm(b)) => cmp_rpm(a, b),
            (Self::Pep440(a), Self::Pep440(b)) => cmp_pep440(a, b),
            (Self::Maven(a), Self::Maven(b)) => cmp_maven(a, b),
            (Self::Hackage(a), Self::Hackage(b)) => a.cmp(b),
            (Self::Jdk(a), Self::Jdk(b)) => a.cmp(b),
            (Self::Nuget(a), Self::Nuget(b)) => a.key().cmp(b.key()),
            (Self::Ruby(a), Self::Ruby(b)) => a.compare(b),
            (Self::Cpan(a), Self::Cpan(b)) => a.components().cmp(b.components()),
            (Self::Alpine(a), Self::Alpine(b)) => a.key.cmp(&b.key),
            (Self::Arch(a), Self::Arch(b)) => a.compare(b),
            (Self::Homebrew(a), Self::Homebrew(b)) => a.cmp(b),
            (Self::Android(a), Self::Android(b)) => a.compare(b),
            (Self::Bitnami(a), Self::Bitnami(b)) => a.compare(b),
            _ => unreachable!("mixed internal version representations"),
        }
    }

    pub(crate) fn needs_order_key(&self) -> bool {
        matches!(self, Self::Maven(_) | Self::Ruby(_) | Self::Arch(_))
    }

    /// Use the same total order for collections, VERS and OSV timelines.
    pub(crate) fn ordered(self) -> OrderedVersion {
        if self.needs_order_key() {
            OrderedVersion::Key(self.sort_key())
        } else {
            OrderedVersion::Native(self)
        }
    }
}

#[derive(Debug)]
pub(crate) enum OrderedVersion {
    Key(super::SortKey),
    Native(ParsedRepr),
}

impl OrderedVersion {
    pub(crate) fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Key(a), Self::Key(b)) => a.cmp(b),
            (Self::Native(a), Self::Native(b)) => a.compare(b),
            _ => unreachable!("mixed internal version orders"),
        }
    }
}

pub(crate) fn parse_for_ecosystem(eco: Ecosystem, input: &str) -> Result<ParsedRepr, String> {
    use Ecosystem as E;
    use ParsedRepr as P;
    let generic = |validate: fn(&str) -> Result<(), String>| {
        validate(input)?;
        Ok(P::Generic(parse_generic(input)))
    };
    match eco {
        E::Generic => Ok(P::Generic(parse_generic(input))),
        E::Semver
        | E::Npm
        | E::Crates
        | E::Hex
        | E::Swift
        | E::Dart
        | E::Julia
        | E::Helm
        | E::Go => {
            if eco == E::Go {
                validate_go(input)?;
            }
            parse_semver_strict(input).map(P::Semver)
        }
        E::Debian => parse_debian(input).map(P::Debian),
        E::Rpm => parse_rpm(input).map(P::Rpm),
        E::Pep440 => parse_pep440(input).map(P::Pep440),
        E::Maven => {
            validate_maven(input)?;
            parse_maven(input).map(P::Maven)
        }
        E::Hackage => parse_hackage(input).map(P::Hackage),
        E::Jdk => parse_jdk(input).map(P::Jdk),
        E::Nuget => parse_nuget(input).map(P::Nuget),
        E::Ruby => parse_ruby(input).map(P::Ruby),
        E::Cpan => parse_cpan(input).map(P::Cpan),
        E::Alpine => parse_alpine(input).map(P::Alpine),
        E::Arch => parse_arch(input).map(P::Arch),
        E::Homebrew => parse_homebrew(input).map(P::Homebrew),
        E::Android => AndroidVersion::parse(input).map(P::Android),
        E::Bitnami => BitnamiVersion::parse(input).map(P::Bitnami),
        E::Composer => generic(validate_composer),
        E::Calver => generic(validate_calver),
        E::Docker => generic(validate_docker),
        E::Conda => generic(validate_conda),
        E::Gentoo => generic(validate_gentoo),
        E::Cran => generic(validate_cran),
        E::Spack => generic(validate_spack),
        E::Terraform => generic(validate_terraform),
        E::Nix => generic(validate_nix),
        E::Freebsd => generic(validate_freebsd),
    }
}
