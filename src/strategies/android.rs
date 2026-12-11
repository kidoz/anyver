//! Android security-bulletin versions: `<branch>:<security patch level>`.
//!
//! An Android security bulletin names an affected version by the release
//! branch and the security patch level (SPL) that fixes it, as in
//! `15:2026-06-01`. Branches are separate release lines (`14`, `16-qpr2`,
//! `17-next`, `12L`), each with its own patch levels, so the colon is not an
//! epoch and a patch level is compared only within its branch.

use std::cmp::Ordering;
use std::sync::Arc;

use super::SortKey;
use crate::parser::{ParsedVersion, Seg};

/// A zero-padded number, as a patch level's month and day are. Leading zeros
/// are kept, but a number wider than `u64` is an error rather than a wrap.
fn parse_number(digits: &str, input: &str) -> Result<u64, String> {
    digits.parse().map_err(|_| format!("Android number too large in '{input}'"))
}

#[derive(Debug, Clone)]
pub(crate) struct AndroidVersion {
    /// The leading number of the branch (0 when it has none) and the rest of
    /// its name, lower-cased. The number is not a release order: branches are
    /// independent lines, and this only keeps them apart deterministically.
    branch: (u64, Arc<str>),
    /// The security patch level split into numbers; empty for `0` or none.
    patch: Vec<u64>,
}

impl AndroidVersion {
    pub(super) fn parse(input: &str) -> Result<Self, String> {
        let text = input.trim();
        let (branch, patch) = match text.split_once(':') {
            Some((branch, patch)) => (branch.trim(), Some(patch.trim())),
            None => (text, None),
        };
        if branch.is_empty() && patch.is_none() {
            return Err("empty Android version".to_string());
        }
        let digits = branch.bytes().take_while(u8::is_ascii_digit).count();
        let (number, qualifier) = branch.split_at(digits);
        let number = if number.is_empty() { 0 } else { parse_number(number, input)? };
        let mut patch_level = Vec::new();
        if let Some(patch) = patch {
            if patch.is_empty() {
                return Err(format!("missing Android security patch level in '{input}'"));
            }
            for part in patch.split(['-', '.']) {
                if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(format!("invalid Android security patch level: '{input}'"));
                }
                patch_level.push(parse_number(part, input)?);
            }
        }
        // `15:0` is the start of the branch: the position of a bare `15`.
        while patch_level.last() == Some(&0) {
            patch_level.pop();
        }
        Ok(Self { branch: (number, qualifier.to_ascii_lowercase().into()), patch: patch_level })
    }

    /// A branch with no colon and its explicit zero patch share a view.
    pub(super) fn version_view(&self, input: &str) -> ParsedVersion {
        let mut segments = Vec::new();
        if self.branch.0 != 0 {
            segments.push(Seg::Num(self.branch.0));
        }
        if !self.branch.1.is_empty() {
            segments.push(Seg::Text(self.branch.1.to_string()));
        }
        segments.extend(self.patch.iter().copied().map(Seg::Num));
        ParsedVersion {
            raw: input.to_owned(),
            epoch: 0,
            segments,
            build: String::new(),
            is_prerelease: false,
            is_postrelease: false,
        }
    }

    /// Project kernel and matching branch events onto one patch timeline.
    pub(crate) fn project_onto(&mut self, target: &Self) -> bool {
        if self.branch.0 == 0 && self.branch.1.is_empty() {
            self.branch.clone_from(&target.branch);
        }
        self.branch == target.branch
    }

    pub(super) fn compare(&self, other: &Self) -> Ordering {
        self.branch.cmp(&other.branch).then_with(|| self.patch.cmp(&other.patch))
    }

    pub(crate) fn sort_key(&self) -> SortKey {
        let mut key = vec![(0, self.branch.0, self.branch.1.to_string())];
        key.extend(self.patch.iter().map(|part| (1, *part, String::new())));
        // Rank 0 ends the patch level below any further component, so a
        // shorter level sorts first, as `Vec` ordering has it.
        key.push((0, 0, String::new()));
        key
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort_key_matches_comparator_all_pairs() {
        let inputs = [
            "15",
            "15:0",
            "15:2026-01-01",
            "15:2026-06-01",
            "15:2026-06",
            "14:2026-11-01",
            "16",
            "16-qpr2:0",
            "16-qpr2:2026-06-01",
            "12L",
            "12l:0",
            "17-next:2026-06-01",
            ":0",
            ":2026-08-05",
            "Kernel",
            "kernel:0",
        ];
        let parsed: Vec<_> = inputs.iter().map(|s| AndroidVersion::parse(s).unwrap()).collect();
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
