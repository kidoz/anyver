//! Shared conversion and extraction helpers used across the Python binding
//! modules: ecosystem resolution, `Seg → Python` conversion, and pulling a
//! parsed representation out of a `Version` or `str` argument.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;

use crate::parser::{Ecosystem, Seg};
use crate::strategies::{ParsedRepr, parse_auto, parse_for_ecosystem};

use super::pyversion::PyVersion;
use std::borrow::Cow;
use std::cmp::Ordering;

pub(crate) fn eco_from_str(input: &str) -> PyResult<Ecosystem> {
    Ecosystem::from_str(input).map_err(value_error)
}

pub(crate) trait SegToPy {
    fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>>;
}

impl SegToPy for Seg {
    fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Seg::Num(n) => (*n).into_pyobject(py).map(Bound::into_any).map_err(Into::into),
            Seg::Wide(digits) => wide_int(py, digits),
            Seg::Text(s) => s.as_str().into_pyobject(py).map(Bound::into_any).map_err(Into::into),
        }
    }
}

/// A Python `int` for a digit run wider than `u64`.
fn wide_int<'py>(py: Python<'py>, digits: &str) -> PyResult<Bound<'py, PyAny>> {
    py.import("builtins")?.getattr("int")?.call1((digits,))
}

/// `ValueError` carrying a parser message. Messages quote the offending input,
/// so they are capped: a megabyte-sized version must not turn into a
/// megabyte-sized exception string.
pub(crate) fn value_error(message: impl Into<String>) -> PyErr {
    const LIMIT: usize = 400;
    let message = message.into();
    let Some(cut) = message.char_indices().map(|(index, _)| index).nth(LIMIT) else {
        return PyValueError::new_err(message);
    };
    let total = message.chars().count();
    PyValueError::new_err(format!("{}… ({total} characters in total)", &message[..cut]))
}

pub(super) fn requested_ecosystem(name: &str) -> PyResult<Option<Ecosystem>> {
    if name.eq_ignore_ascii_case("auto") { Ok(None) } else { eco_from_str(name).map(Some) }
}

/// Frozen Python versions and UTF-8 views stay borrowed for as long as
/// their owning Python objects are held. No Python calls during comparison.
#[derive(Clone, Copy)]
pub(super) enum Input<'a> {
    Text(&'a str),
    Version(&'a PyVersion),
}

impl<'a> Input<'a> {
    pub(super) fn extract(obj: &'a Bound<'_, PyAny>) -> PyResult<Self> {
        if let Ok(v) = obj.cast::<PyVersion>() {
            Ok(Self::Version(v.get()))
        } else {
            obj.extract::<&str>()
                .map(Self::Text)
                .map_err(|_| PyTypeError::new_err("expected Version or str"))
        }
    }

    pub(super) fn raw(self) -> &'a str {
        match self {
            Self::Text(s) => s,
            Self::Version(v) => &v.view().raw,
        }
    }

    pub(super) fn parse(
        self,
        requested: Option<Ecosystem>,
    ) -> Result<(Ecosystem, Cow<'a, ParsedRepr>), String> {
        if let Self::Version(v) = self
            && requested.is_none_or(|eco| v.eco == eco)
        {
            return Ok((v.eco, Cow::Borrowed(&v.repr)));
        }
        let raw = self.raw();
        let (eco, parsed) = match requested {
            Some(eco) => (eco, parse_for_ecosystem(eco, raw)?),
            None => parse_auto(raw),
        };
        Ok((eco, Cow::Owned(parsed)))
    }

    pub(super) fn compare(
        self,
        other: Self,
        requested: Option<Ecosystem>,
    ) -> Result<Ordering, String> {
        let (eco, left) = self.parse(requested)?;
        let (_, right) = other.parse(Some(eco))?;
        Ok(left.compare(&right))
    }
}
