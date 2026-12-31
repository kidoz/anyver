//! Lexing and validation shared across all range syntaxes.
use super::{Comparator, RangeOp};

/// Split a leading comparison operator off a token, if it has one.
pub(super) fn split_operator(t: &str) -> Option<(RangeOp, &str)> {
    // Two-character operators must be tested before their one-character
    // prefixes so `>=` never binds as `>`.
    const OPS: [(&str, RangeOp); 6] = [
        (">=", RangeOp::Ge),
        ("<=", RangeOp::Le),
        ("!=", RangeOp::Ne),
        ("==", RangeOp::Eq),
        (">", RangeOp::Gt),
        ("<", RangeOp::Lt),
    ];
    OPS.iter().find_map(|(prefix, op)| t.strip_prefix(prefix).map(|rest| (*op, rest.trim())))
}

pub(super) fn parse_comparator(token: &str) -> Result<Comparator, String> {
    let t = token.trim();
    let Some((op, version)) = split_operator(t) else {
        return Err(format!(
            "invalid comparator: '{t}'; expected operator (>=, <=, >, <, ==, !=) followed by version"
        ));
    };
    if version.is_empty() {
        return Err(format!("missing version in comparator '{token}'"));
    }
    Ok(Comparator { op, version: version.to_string() })
}

pub(super) fn validate_bound(version: &str) -> Result<(), String> {
    if version.contains(['<', '>', '=']) {
        return Err(format!("invalid comparator version: '{version}'"));
    }
    Ok(())
}

pub(super) fn split_branch(branch: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut interval_depth = 0usize;
    for ch in branch.chars() {
        match ch {
            '[' | '(' => {
                interval_depth += 1;
                buf.push(ch);
            }
            ']' | ')' => {
                interval_depth = interval_depth.saturating_sub(1);
                buf.push(ch);
            }
            ',' if interval_depth == 0 => {
                if !buf.trim().is_empty() {
                    out.push(buf.trim().to_string());
                }
                buf.clear();
            }
            c if c.is_whitespace() && interval_depth == 0 => {
                if !buf.trim().is_empty() {
                    out.push(buf.trim().to_string());
                }
                buf.clear();
            }
            _ => buf.push(ch),
        }
    }
    if !buf.trim().is_empty() {
        out.push(buf.trim().to_string());
    }

    let mut merged = Vec::with_capacity(out.len());
    let mut i = 0usize;
    while i < out.len() {
        if matches!(out[i].as_str(), ">=" | "<=" | "!=" | "==" | "~=" | ">" | "<")
            && i + 1 < out.len()
        {
            merged.push(format!("{}{}", out[i], out[i + 1]));
            i += 2;
        } else {
            merged.push(out[i].clone());
            i += 1;
        }
    }
    merged
}
