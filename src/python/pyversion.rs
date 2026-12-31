//! The `Version` Python class (`PyVersion`) and its methods: construction,
//! rich comparison, accessors, segment/release views, dict and pickle
//! round-tripping, and the `sort_key` encoding.

use pyo3::basic::CompareOp;
use pyo3::exceptions::{PyIndexError, PyTypeError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use std::cmp::Ordering;

use crate::parser::{Ecosystem, ParsedVersion, Seg};
use crate::strategies::{ParsedRepr, parse_auto, parse_for_ecosystem};

use super::conv::{Input, SegToPy, eco_from_str, value_error};

#[pyclass(name = "Version", module = "anyver", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub(crate) struct PyVersion {
    projection: Option<ParsedVersion>,
    pub(crate) eco: Ecosystem,
    pub(crate) repr: ParsedRepr,
}

impl PyVersion {
    pub(super) fn view(&self) -> &ParsedVersion {
        match &self.repr {
            ParsedRepr::Generic(parsed) => parsed,
            _ => self.projection.as_ref().expect("native version has a metadata view"),
        }
    }

    fn release_number<'py>(&self, py: Python<'py>, index: usize) -> PyResult<Bound<'py, PyAny>> {
        if let ParsedRepr::Pep440(v) = &self.repr
            && index >= v.release_len
        {
            return Ok(0u64.into_pyobject(py)?.into_any());
        }
        self.number_at(py, index)
    }
}

#[pymethods]
impl PyVersion {
    #[new]
    #[pyo3(signature = (version, ecosystem = "auto"))]
    pub(crate) fn new(version: &str, ecosystem: &str) -> PyResult<Self> {
        let (eco, repr) = if ecosystem.eq_ignore_ascii_case("auto") {
            parse_auto(version)
        } else {
            let eco = eco_from_str(ecosystem)?;
            let repr = parse_for_ecosystem(eco, version).map_err(value_error)?;
            (eco, repr)
        };
        let projection =
            (!matches!(repr, ParsedRepr::Generic(_))).then(|| repr.version_view(version));
        Ok(PyVersion { projection, eco, repr })
    }

    fn __richcmp__<'py>(
        &self,
        py: Python<'py>,
        other: &Bound<'py, PyAny>,
        op: CompareOp,
    ) -> PyResult<Bound<'py, PyAny>> {
        let equality = matches!(op, CompareOp::Eq | CompareOp::Ne);
        let ord = if let Ok(v) = other.extract::<PyRef<PyVersion>>() {
            if self.eco != v.eco {
                if equality {
                    return Ok(matches!(op, CompareOp::Ne)
                        .into_pyobject(py)?
                        .to_owned()
                        .into_any());
                }
                return Err(PyTypeError::new_err(
                    "ordering requires matching ecosystems; use compare()",
                ));
            }
            self.repr.compare(&v.repr)
        } else if equality {
            return Ok(py.NotImplemented().into_bound(py));
        } else if let Ok(s) = other.extract::<String>() {
            let parsed = parse_for_ecosystem(self.eco, &s).map_err(value_error)?;
            self.repr.compare(&parsed)
        } else {
            return Ok(py.NotImplemented().into_bound(py));
        };
        let result = match op {
            CompareOp::Lt => ord == Ordering::Less,
            CompareOp::Le => ord != Ordering::Greater,
            CompareOp::Eq => ord == Ordering::Equal,
            CompareOp::Ne => ord != Ordering::Equal,
            CompareOp::Gt => ord == Ordering::Greater,
            CompareOp::Ge => ord != Ordering::Less,
        };
        Ok(result.into_pyobject(py)?.to_owned().into_any())
    }

    fn __str__(&self) -> &str {
        &self.view().raw
    }

    fn __repr__(&self) -> String {
        format!("Version('{}')", self.view().raw)
    }

    fn __len__(&self) -> usize {
        self.view().segments.len()
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    fn __getitem__<'py>(&self, py: Python<'py>, idx: isize) -> PyResult<Bound<'py, PyAny>> {
        let len = self.view().segments.len() as isize;
        let real_idx = if idx < 0 { len + idx } else { idx };
        if real_idx < 0 || real_idx >= len {
            return Err(PyIndexError::new_err(format!(
                "segment index {idx} out of range (version has {len} segments)"
            )));
        }
        self.view().segments[real_idx as usize].to_py(py)
    }

    fn __bool__(&self) -> bool {
        !self.view().segments.is_empty()
    }

    fn __hash__(&self) -> u64 {
        use std::collections::hash_map::{DefaultHasher, RandomState};
        use std::hash::{BuildHasher, Hash, Hasher};
        use std::sync::OnceLock;
        // Python randomizes its own string hashes per process. Mix in a
        // process-wide random seed so that `Version` hashes are not more
        // predictable than the strings they are built from.
        static SEED: OnceLock<u64> = OnceLock::new();
        let seed = *SEED.get_or_init(|| RandomState::new().hash_one(0u8));
        let mut hasher = DefaultHasher::new();
        seed.hash(&mut hasher);
        self.eco.as_str().hash(&mut hasher);
        match &self.repr {
            ParsedRepr::Rpm(v) => v.hash_key().hash(&mut hasher),
            ParsedRepr::Debian(v) => v.hash_key().hash(&mut hasher),
            ParsedRepr::Maven(v) => v.canonical().hash(&mut hasher),
            ParsedRepr::Arch(v) => v.hash_key().hash(&mut hasher),
            _ => self.repr.sort_key().hash(&mut hasher),
        }
        hasher.finish()
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.segments(py)?.call_method0("__iter__")
    }

    #[getter]
    fn raw(&self) -> &str {
        &self.view().raw
    }

    #[getter]
    fn ecosystem(&self) -> &'static str {
        self.eco.as_str()
    }

    #[getter]
    fn epoch(&self) -> u64 {
        self.view().epoch
    }

    #[getter]
    fn build(&self) -> &str {
        &self.view().build
    }

    #[getter]
    pub(crate) fn is_prerelease(&self) -> bool {
        self.repr.release_flags(|| (self.view().is_prerelease, self.view().is_postrelease)).0
    }

    #[getter]
    fn is_postrelease(&self) -> bool {
        self.repr.release_flags(|| (self.view().is_prerelease, self.view().is_postrelease)).1
    }

    #[getter]
    fn is_stable(&self) -> bool {
        !self.is_prerelease()
    }

    #[getter]
    fn count(&self) -> usize {
        self.view().segments.len()
    }

    /// The numeric segment at `index` as a Python `int`; missing or text → 0.
    fn number_at<'py>(&self, py: Python<'py>, index: usize) -> PyResult<Bound<'py, PyAny>> {
        match self.view().segments.get(index) {
            Some(value @ (Seg::Num(_) | Seg::Wide(_))) => value.to_py(py),
            _ => 0u64.into_pyobject(py).map(Bound::into_any).map_err(Into::into),
        }
    }

    #[getter]
    fn major<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.release_number(py, 0)
    }

    #[getter]
    fn minor<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.release_number(py, 1)
    }

    #[getter]
    fn patch<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.release_number(py, 2)
    }

    fn segments<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let items: Vec<Bound<'py, PyAny>> =
            self.view().segments.iter().map(|s| s.to_py(py)).collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, items)
    }

    fn release<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let release_len = match &self.repr {
            ParsedRepr::Semver(_) => 3,
            _ => self.view().segments.len(),
        };
        let nums: Vec<Bound<'py, PyAny>> = self
            .view()
            .segments
            .iter()
            .take(release_len)
            .take_while(|s| matches!(s, Seg::Num(_) | Seg::Wide(_)))
            .map(|s| s.to_py(py))
            .collect::<PyResult<Vec<_>>>()?;
        PyTuple::new(py, nums)
    }

    #[pyo3(signature = (other, ecosystem = None))]
    fn compare(&self, other: &Bound<'_, PyAny>, ecosystem: Option<&str>) -> PyResult<i32> {
        let eco = match ecosystem {
            None => self.eco,
            Some(s) if s.eq_ignore_ascii_case("auto") => self.eco,
            Some(s) => eco_from_str(s)?,
        };
        let reparsed;
        let left = if eco == self.eco {
            &self.repr
        } else {
            reparsed = parse_for_ecosystem(eco, &self.view().raw).map_err(value_error)?;
            &reparsed
        };
        let (_, right) = Input::extract(other)?.parse(Some(eco)).map_err(value_error)?;
        Ok(match left.compare(&right) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        })
    }

    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("raw", &self.view().raw)?;
        dict.set_item("ecosystem", self.eco.as_str())?;
        dict.set_item("epoch", self.view().epoch)?;
        dict.set_item("major", self.major(py)?)?;
        dict.set_item("minor", self.minor(py)?)?;
        dict.set_item("patch", self.patch(py)?)?;
        dict.set_item("build", &self.view().build)?;
        dict.set_item("is_prerelease", self.is_prerelease())?;
        dict.set_item("is_postrelease", self.is_postrelease())?;
        Ok(dict)
    }

    /// Reconstruct a Version from the dict produced by `to_dict()`.
    #[classmethod]
    fn from_dict(_cls: &Bound<'_, PyType>, data: &Bound<'_, PyDict>) -> PyResult<Self> {
        let raw: String = match data.get_item("raw")? {
            Some(v) => v.extract()?,
            None => return Err(value_error("missing 'raw' key")),
        };
        let eco: String = match data.get_item("ecosystem")? {
            Some(v) => v.extract()?,
            None => "auto".to_string(),
        };
        PyVersion::new(&raw, &eco)
    }

    /// Classmethod alternative to the constructor; raises `ValueError` on invalid input.
    #[classmethod]
    #[pyo3(signature = (version, ecosystem = "auto"))]
    fn parse(_cls: &Bound<'_, PyType>, version: &str, ecosystem: &str) -> PyResult<Self> {
        PyVersion::new(version, ecosystem)
    }

    /// Fallible parse; returns None instead of raising on invalid input.
    #[staticmethod]
    #[pyo3(signature = (version, ecosystem = "auto"))]
    fn try_parse(version: &str, ecosystem: &str) -> Option<Self> {
        PyVersion::new(version, ecosystem).ok()
    }

    /// Pickle support. Restores via `Version(raw, ecosystem)` so the parsed
    /// state is rebuilt identically.
    fn __reduce__<'py>(slf: &Bound<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let inner = slf.borrow();
        let args = PyTuple::new(
            py,
            vec![
                inner.view().raw.clone().into_pyobject(py)?.into_any(),
                inner.eco.as_str().into_pyobject(py)?.into_any(),
            ],
        )?;
        let type_obj = slf.get_type();
        PyTuple::new(py, vec![type_obj.into_any(), args.into_any()])
    }

    fn sort_key<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, self.repr.sort_key())
    }
}
