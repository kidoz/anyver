//! PEP 440 grammar, normalization, and comparison keys.

use std::cmp::Ordering;

use crate::parser::{ParsedVersion, Seg, strip_v};

/// A portable lexicographic key element. Numeric values retain all 64 bits.
pub(crate) type KeyPart = (i32, u64, String);

#[derive(Debug, Clone)]
pub(crate) struct Pep440Version {
    key: Vec<KeyPart>,
    pub(crate) release_len: usize,
    suffixes: Vec<Suffix>,
    pub(crate) is_prerelease: bool,
    pub(crate) is_postrelease: bool,
}

impl Pep440Version {
    /// Restore the written release precision after key normalization. A
    /// hyphen followed by digits denotes a postrelease, not a patch number.
    pub(super) fn version_view(&self, input: &str) -> ParsedVersion {
        let mut parts = self.key[1..].iter();
        let mut segments: Vec<_> =
            parts.by_ref().take_while(|part| part.0 == 1).map(|part| Seg::Num(part.1)).collect();
        segments.resize(self.release_len, Seg::Num(0));
        for suffix in &self.suffixes {
            segments.push(Seg::Text(suffix.name.into()));
            if let Some(n) = suffix.number {
                segments.push(Seg::Num(n));
            }
        }
        ParsedVersion {
            raw: input.into(),
            epoch: self.key[0].1,
            segments,
            build: input.trim().split_once('+').map_or_else(String::new, |(_, label)| label.into()),
            is_prerelease: self.is_prerelease,
            is_postrelease: self.is_postrelease,
        }
    }

    pub(crate) fn key(&self) -> &[KeyPart] {
        &self.key
    }
}

fn number(input: &mut &str) -> Result<Option<u64>, String> {
    let len = input.bytes().take_while(u8::is_ascii_digit).count();
    if len == 0 {
        return Ok(None);
    }
    let value = input[..len].parse().map_err(|_| "PEP 440 number exceeds u64".to_string())?;
    *input = &input[len..];
    Ok(Some(value))
}

#[derive(Clone, Copy, Debug)]
struct Suffix {
    name: &'static str,
    number: Option<u64>,
}

fn suffix(input: &mut &str, names: &[&'static str]) -> Result<Option<Suffix>, String> {
    let rest = input.strip_prefix(['.', '-', '_']).unwrap_or(input);
    for &name in names {
        if let Some(tail) = rest.strip_prefix(name) {
            let mut tail = tail.strip_prefix(['.', '-', '_']).unwrap_or(tail);
            let value = number(&mut tail)?;
            *input = tail;
            return Ok(Some(Suffix { name, number: value }));
        }
    }
    Ok(None)
}

fn release_numbers(rest: &mut &str) -> Result<(u64, Vec<u64>), String> {
    let first = number(rest)?.ok_or_else(|| format!("invalid PEP 440 release: '{rest}'"))?;
    let (epoch, first_release) = if let Some(tail) = rest.strip_prefix('!') {
        *rest = tail;
        (first, number(rest)?.ok_or("missing PEP 440 release")?)
    } else {
        (0, first)
    };
    let mut release = vec![first_release];
    while rest.starts_with('.') && rest.as_bytes().get(1).is_some_and(u8::is_ascii_digit) {
        *rest = &rest[1..];
        release.push(number(rest)?.ok_or("missing release number")?);
    }
    Ok((epoch, release))
}

/// The first development release outside the compatible release prefix.
pub(crate) fn compatible_upper_bound(input: &str) -> Result<String, String> {
    parse_pep440(input)?;
    if input.contains('+') {
        return Err("local labels are invalid in a compatible release specifier".to_string());
    }
    let mut rest = strip_v(input.trim());
    let (epoch, mut release) = release_numbers(&mut rest)?;
    release.pop();
    let last = release.last_mut().ok_or("compatible release requires at least two components")?;
    *last = last.checked_add(1).ok_or("range upper bound exceeds u64")?;
    let prefix = release.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
    Ok(format!("{epoch}!{prefix}.dev0"))
}

pub(crate) fn parse_pep440(input: &str) -> Result<Pep440Version, String> {
    let lower = input.trim().to_ascii_lowercase();
    let mut rest = strip_v(&lower);
    let (epoch, mut release) = release_numbers(&mut rest)?;
    let pre = suffix(&mut rest, &["alpha", "beta", "preview", "pre", "rc", "a", "b", "c"])?;
    let post = if rest.starts_with('-') && rest.as_bytes().get(1).is_some_and(u8::is_ascii_digit) {
        rest = &rest[1..];
        Some(Suffix { name: "post", number: number(&mut rest)? })
    } else {
        suffix(&mut rest, &["post", "rev", "r"])?
    };
    let dev = suffix(&mut rest, &["dev"])?;
    let local = if let Some(label) = rest.strip_prefix('+') {
        rest = "";
        let mut parts = Vec::new();
        for part in label.split(['.', '-', '_']) {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return Err(format!("invalid PEP 440 local label: '{label}'"));
            }
            parts.push(if part.bytes().all(|b| b.is_ascii_digit()) {
                (2, part.parse().map_err(|_| "PEP 440 local number exceeds u64")?, String::new())
            } else {
                (1, 0, part.to_string())
            });
        }
        parts
    } else {
        Vec::new()
    };
    if !rest.is_empty() {
        return Err(format!("invalid PEP 440 suffix: '{rest}'"));
    }
    let release_len = release.len();
    while release.last() == Some(&0) {
        release.pop();
    }
    let mut key = vec![(0, epoch, String::new())];
    key.extend(release.into_iter().map(|n| (1, n, String::new())));
    key.push((0, 0, String::new())); // end of release tuple
    key.push(match pre {
        Some(tag) => {
            let rank = match tag.name {
                "a" | "alpha" => 1,
                "b" | "beta" => 2,
                _ => 3,
            };
            (rank, tag.number.unwrap_or(0), String::new())
        }
        None if dev.is_some() && post.is_none() => (0, 0, String::new()),
        None => (4, 0, String::new()),
    });
    key.push((i32::from(post.is_some()), post.and_then(|s| s.number).unwrap_or(0), String::new()));
    key.push((i32::from(dev.is_none()), dev.and_then(|s| s.number).unwrap_or(0), String::new()));
    key.extend(local);
    Ok(Pep440Version {
        key,
        release_len,
        suffixes: [pre, post, dev].into_iter().flatten().collect(),
        is_prerelease: pre.is_some() || dev.is_some(),
        is_postrelease: post.is_some(),
    })
}

pub(crate) fn cmp_pep440(a: &Pep440Version, b: &Pep440Version) -> Ordering {
    a.key.cmp(&b.key)
}
