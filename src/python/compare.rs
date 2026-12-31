//! Module-level comparison functions exposed to Python: the `compare`/`gt`/
//! `lt`/… predicates, `sort_versions`, `batch_compare`, and `min`/`max`.
//!
//! [`compare_str_with_ecosystem`] is the shared string-comparison primitive
//! used by the string predicates and the crate's unit tests.

use pyo3::prelude::*;
use std::cmp::Ordering;

use crate::parser::Ecosystem;
use crate::strategies::{OrderedVersion, parse_for_ecosystem};

use super::conv::{Input, requested_ecosystem, value_error};
use super::pyversion::PyVersion;
use super::stable::{Selection, select};

pub(crate) fn compare_str_with_ecosystem(a: &str, b: &str, ecosystem: &str) -> PyResult<Ordering> {
    Input::Text(a).compare(Input::Text(b), requested_ecosystem(ecosystem)?).map_err(value_error)
}

#[pyfunction]
pub(crate) fn compare_semver_strict(a: &str, b: &str) -> PyResult<i32> {
    let pa = parse_for_ecosystem(Ecosystem::Semver, a).map_err(value_error)?;
    let pb = parse_for_ecosystem(Ecosystem::Semver, b).map_err(value_error)?;
    Ok(match pa.compare(&pb) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    })
}

#[pyfunction]
#[pyo3(signature = (s, ecosystem = "auto"))]
pub(crate) fn version(s: &str, ecosystem: &str) -> PyResult<PyVersion> {
    PyVersion::new(s, ecosystem)
}

#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn compare(
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    ecosystem: &str,
) -> PyResult<i32> {
    let order = Input::extract(a)?
        .compare(Input::extract(b)?, requested_ecosystem(ecosystem)?)
        .map_err(value_error)?;
    Ok(order as i32)
}

const BATCH_SIZE: usize = 256;

#[pyfunction(signature = (versions, ecosystem = "generic"))]
pub(crate) fn sort_versions<'py>(
    py: Python<'py>,
    versions: &Bound<'py, PyAny>,
    ecosystem: &str,
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let mut requested = requested_ecosystem(ecosystem)?;
    let mut pairs: Vec<(OrderedVersion, Py<PyAny>)> = Vec::new();
    for obj in versions.try_iter()? {
        let obj = obj?;
        let (eco, parsed) = Input::extract(&obj)?.parse(requested).map_err(value_error)?;
        requested = Some(eco);
        pairs.push((parsed.into_owned().ordered(), obj.unbind()));
    }
    let large = pairs.len() >= BATCH_SIZE;
    let mut sort = || pairs.sort_by(|a, b| a.0.compare(&b.0));
    if large {
        py.detach(sort);
    } else {
        sort();
    }
    Ok(pairs.into_iter().map(|(_, obj)| obj.into_bound(py)).collect())
}

#[pyfunction(signature = (pairs, ecosystem = "generic"))]
pub(crate) fn batch_compare(pairs: &Bound<'_, PyAny>, ecosystem: &str) -> PyResult<Vec<i32>> {
    let requested = requested_ecosystem(ecosystem)?;
    let mut pairs = pairs.try_iter()?;
    let mut results = Vec::new();
    loop {
        // Keep the Python owners alive for the borrowed inputs in this chunk.
        let owners = pairs
            .by_ref()
            .take(BATCH_SIZE)
            .map(|pair| pair?.extract::<(Bound<'_, PyAny>, Bound<'_, PyAny>)>())
            .collect::<PyResult<Vec<_>>>()?;
        let inputs = owners
            .iter()
            .map(|(a, b)| Ok((Input::extract(a)?, Input::extract(b)?)))
            .collect::<PyResult<Vec<_>>>()?;
        let mut compare_chunk = || -> Result<(), String> {
            for &(a, b) in &inputs {
                results.push(a.compare(b, requested)? as i32);
            }
            Ok(())
        };
        if owners.len() < BATCH_SIZE {
            compare_chunk().map_err(value_error)?;
            return Ok(results);
        }
        pairs.py().detach(compare_chunk).map_err(value_error)?;
    }
}

#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn gt(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    Ok(compare_str_with_ecosystem(a, b, ecosystem)? == Ordering::Greater)
}
#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn ge(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    Ok(compare_str_with_ecosystem(a, b, ecosystem)? != Ordering::Less)
}
#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn lt(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    Ok(compare_str_with_ecosystem(a, b, ecosystem)? == Ordering::Less)
}
#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn le(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    Ok(compare_str_with_ecosystem(a, b, ecosystem)? != Ordering::Greater)
}
#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn eq(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    Ok(compare_str_with_ecosystem(a, b, ecosystem)? == Ordering::Equal)
}
#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn ne(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    Ok(compare_str_with_ecosystem(a, b, ecosystem)? != Ordering::Equal)
}

#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn gte(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    ge(a, b, ecosystem)
}

#[pyfunction(signature = (a, b, ecosystem = "generic"))]
pub(crate) fn lte(a: &str, b: &str, ecosystem: &str) -> PyResult<bool> {
    le(a, b, ecosystem)
}

#[pyfunction(signature = (versions, ecosystem = "generic"))]
pub(crate) fn max_version<'py>(
    versions: &Bound<'py, PyAny>,
    ecosystem: &str,
) -> PyResult<Bound<'py, PyAny>> {
    select(versions, ecosystem, Selection::Max)
}

#[pyfunction(signature = (versions, ecosystem = "generic"))]
pub(crate) fn min_version<'py>(
    versions: &Bound<'py, PyAny>,
    ecosystem: &str,
) -> PyResult<Bound<'py, PyAny>> {
    select(versions, ecosystem, Selection::Min)
}
