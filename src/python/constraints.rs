//! Version constraint parsing and evaluation: bare operators (`>=1.0,<2.0`),
//! OR groups (`^1.0 || ^2.0`), and npm/cargo-style shorthand ranges
//! (`^1.2.3`, `~1.2`, `1.2.x`, `*`), plus the `satisfies` entry point.

use pyo3::prelude::*;

use crate::ranges::RangeSet;

use super::conv::{eco_from_str, value_error};

#[cfg(test)]
pub(crate) fn parse_constraint(spec: &str) -> Result<(&str, &str), String> {
    let s = spec.trim();
    if let Some(v) = s.strip_prefix(">=") {
        Ok((">=", v.trim()))
    } else if let Some(v) = s.strip_prefix("<=") {
        Ok(("<=", v.trim()))
    } else if let Some(v) = s.strip_prefix("!=") {
        Ok(("!=", v.trim()))
    } else if let Some(v) = s.strip_prefix("==") {
        Ok(("==", v.trim()))
    } else if let Some(v) = s.strip_prefix('>') {
        Ok((">", v.trim()))
    } else if let Some(v) = s.strip_prefix('<') {
        Ok(("<", v.trim()))
    } else {
        Err(format!(
            "invalid constraint: '{s}'; expected operator (>=, <=, >, <, ==, !=) followed by version"
        ))
    }
}

/// A reusable, validated range. All bounds are compiled at construction.
#[pyclass(name = "VersionRange", module = "anyver", frozen)]
pub(crate) struct PyVersionRange(RangeSet);

#[pymethods]
impl PyVersionRange {
    #[new]
    #[pyo3(signature = (range, ecosystem="generic"))]
    fn new(range: &str, ecosystem: &str) -> PyResult<Self> {
        RangeSet::parse(range, eco_from_str(ecosystem)?).map(Self).map_err(value_error)
    }

    #[getter]
    fn ecosystem(&self) -> &'static str {
        self.0.ecosystem().as_str()
    }

    fn contains(&self, version: &str) -> PyResult<bool> {
        self.0.contains(version).map_err(value_error)
    }

    fn __contains__(&self, version: &str) -> PyResult<bool> {
        self.contains(version)
    }

    fn intersects(&self, other: &Self) -> PyResult<bool> {
        self.0.intersects(&other.0).map_err(value_error)
    }
}

/// Check whether `version` satisfies `constraint`.
///
/// Supported syntax:
///   - Operators: `>=`, `<=`, `>`, `<`, `==`, `!=`
///   - AND via comma: `>=1.0,<2.0`
///   - OR via `||`: `^1.0 || ^2.0`
///   - Shorthand: `^1.2.3`, `~1.2`, `1.2.x`, `*`
#[pyfunction(signature = (version, constraint, ecosystem = "generic"))]
pub(crate) fn satisfies(version: &str, constraint: &str, ecosystem: &str) -> PyResult<bool> {
    range_contains(version, constraint, ecosystem)
}

#[pyfunction(signature = (version, range, ecosystem = "generic"))]
pub(crate) fn range_contains(version: &str, range: &str, ecosystem: &str) -> PyResult<bool> {
    PyVersionRange::new(range, ecosystem)?.contains(version)
}

#[pyfunction(signature = (left, right, ecosystem = "generic"))]
pub(crate) fn ranges_intersect(left: &str, right: &str, ecosystem: &str) -> PyResult<bool> {
    let eco = eco_from_str(ecosystem)?;
    let left = RangeSet::parse(left, eco).map_err(value_error)?;
    let right = RangeSet::parse(right, eco).map_err(value_error)?;
    left.intersects(&right).map_err(value_error)
}
