//! Bitnami container image tags.
//!
//! A Bitnami tag is the application's version followed by the base image and
//! Bitnami's rebuild counter: `6.4.3-debian-12-r10` is revision 10 of the
//! image shipping application version 6.4.3. Neither suffix is part of the
//! application's version. Read as one — the tag is also a valid `SemVer`
//! pre-release — a rebuild of 6.4.3 sorts *below* 6.4.3, below the very fix
//! it carries.

use std::cmp::Ordering;

use super::SortKey;
use super::generic::{cmp_parsed, generic_sort_key};
use crate::parser::{ParsedVersion, parse_generic};

/// The base images Bitnami names in its tags. A tag naming another one keeps
/// its suffix: the application version of a tag is never guessed.
const DISTROS: [&str; 4] = ["alpine", "debian", "ol", "photon"];

#[derive(Debug, Clone)]
pub(crate) struct BitnamiVersion {
    /// The application version with both suffixes removed.
    app: ParsedVersion,
    /// Bitnami's rebuild counter; 0 for a tag without one.
    revision: u64,
}

impl BitnamiVersion {
    pub(super) fn parse(input: &str) -> Result<Self, String> {
        let tag = input.trim();
        if !tag.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric) {
            return Err(format!("invalid Bitnami tag: '{input}'"));
        }
        // The revision is the last component: `-r10`.
        let (body, revision) = match tag.rsplit_once("-r") {
            Some((body, digits))
                if !body.is_empty()
                    && !digits.is_empty()
                    && digits.bytes().all(|b| b.is_ascii_digit()) =>
            {
                let revision =
                    digits.parse().map_err(|_| format!("invalid Bitnami tag: '{input}'"))?;
                (body, revision)
            }
            _ => (tag, 0),
        };
        // Before it sits the base image: `-debian-12`, `-ol-7`, `-alpine-3.18`.
        let app = match body.rsplit_once('-') {
            Some((app, version)) if is_version(version) => DISTROS
                .iter()
                .find_map(|distro| app.strip_suffix(distro))
                .filter(|rest| rest.ends_with('-'))
                .map_or(body, |rest| &rest[..rest.len() - 1]),
            _ => body,
        };
        Ok(Self { app: parse_generic(app), revision })
    }

    pub(crate) fn advance_revision(&mut self) -> bool {
        let Some(next) = self.revision.checked_add(1) else {
            return false;
        };
        self.revision = next;
        true
    }

    pub(super) fn version_view(&self, input: &str) -> ParsedVersion {
        let mut view = self.app.clone();
        input.clone_into(&mut view.raw);
        view
    }

    pub(super) fn compare(&self, other: &Self) -> Ordering {
        // The application version orders first; a rebuild ranks above the
        // release it rebuilds and below any later release of it.
        cmp_parsed(&self.app, &other.app).then_with(|| self.revision.cmp(&other.revision))
    }

    pub(crate) fn sort_key(&self) -> SortKey {
        let mut key = generic_sort_key(&self.app);
        key.push((0, self.revision, String::new()));
        key
    }
}

/// The application version of a Bitnami tag. A string that is not a tag is
/// returned unchanged, as it already is the application's version.
pub(crate) fn bitnami_app_version(input: &str) -> String {
    BitnamiVersion::parse(input).map_or_else(|_| input.trim().to_string(), |tag| tag.app.raw)
}

/// A distro version is digits with optional dots, as in `12` or `3.18`.
fn is_version(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort_key_matches_comparator_all_pairs() {
        let inputs = [
            "6.4.2",
            "6.4.3",
            "6.4.3-r0",
            "6.4.3-r2",
            "6.4.3-r10",
            "6.4.3-debian-12-r10",
            "6.4.3-debian-11-r10",
            "6.4.4-debian-12-r0",
            "1.0.0",
            "1.0.0-rc-2",
            "1.0.0-rc-10",
            "latest",
        ];
        let parsed: Vec<_> = inputs.iter().map(|s| BitnamiVersion::parse(s).unwrap()).collect();
        for (i, a) in parsed.iter().enumerate() {
            for (j, b) in parsed.iter().enumerate() {
                assert_eq!(
                    a.sort_key().cmp(&b.sort_key()),
                    a.compare(b),
                    "{} versus {}",
                    inputs[i],
                    inputs[j]
                );
            }
        }
    }
}
