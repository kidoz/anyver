//! Streaming selection with the same tie rules as a stable sort.
use super::conv::{Input, requested_ecosystem, value_error};
use crate::parser::Ecosystem;
use crate::strategies::{OrderedVersion, ParsedRepr};
use pyo3::prelude::*;
use std::borrow::Cow;

pub(super) enum Selection {
    Min,
    Max,
    LatestStable,
}

fn candidate<'a>(
    obj: &'a Bound<'_, PyAny>,
    requested: &mut Option<Ecosystem>,
    stable_only: bool,
) -> PyResult<Option<Cow<'a, ParsedRepr>>> {
    let input = Input::extract(obj)?;
    let (eco, repr) = input.parse(*requested).map_err(value_error)?;
    *requested = Some(eco);
    if stable_only {
        let pre = match input {
            Input::Version(v) if v.eco == eco => v.is_prerelease(),
            _ => {
                repr.release_flags(|| {
                    let view = repr.version_view(input.raw());
                    (view.is_prerelease, view.is_postrelease)
                })
                .0
            }
        };
        if pre {
            return Ok(None);
        }
    }
    Ok(Some(repr))
}

pub(super) fn select<'py>(
    versions: &Bound<'py, PyAny>,
    ecosystem: &str,
    selection: Selection,
) -> PyResult<Bound<'py, PyAny>> {
    let mut requested = requested_ecosystem(ecosystem)?;
    let mut best: Option<(OrderedVersion, Bound<'py, PyAny>)> = None;
    let mut empty = true;
    for obj in versions.try_iter()? {
        let obj = obj?;
        empty = false;
        let Some(parsed) =
            candidate(&obj, &mut requested, matches!(selection, Selection::LatestStable))?
        else {
            continue;
        };
        let next = parsed.into_owned().ordered();
        if best.as_ref().is_none_or(|(current, _)| match selection {
            Selection::Min => next.compare(current).is_lt(),
            Selection::Max | Selection::LatestStable => !next.compare(current).is_lt(),
        }) {
            best = Some((next, obj));
        }
    }
    best.map(|(_, obj)| obj).ok_or_else(|| {
        value_error(if empty { "empty sequence" } else { "no stable versions found" })
    })
}

#[pyfunction(signature = (versions, ecosystem = "generic"))]
pub(crate) fn stable_versions<'py>(
    versions: &Bound<'py, PyAny>,
    ecosystem: &str,
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let mut requested = requested_ecosystem(ecosystem)?;
    let mut stable = Vec::new();
    for obj in versions.try_iter()? {
        let obj = obj?;
        if candidate(&obj, &mut requested, true)?.is_some() {
            stable.push(obj);
        }
    }
    Ok(stable)
}

#[pyfunction(signature = (versions, ecosystem = "generic"))]
pub(crate) fn latest_stable<'py>(
    versions: &Bound<'py, PyAny>,
    ecosystem: &str,
) -> PyResult<Bound<'py, PyAny>> {
    select(versions, ecosystem, Selection::LatestStable)
}
