//! Python bindings for PURL, VERS, and OSV affected-range helpers.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use crate::parser::Ecosystem;
use crate::security::{
    MAX_OSV_BYTES, MAX_OSV_FIELD, MAX_OSV_ITEMS, OsvEvent, OsvRange, OsvRecord, Purl, Vers,
    osv_ecosystem as resolve_osv_ecosystem, validate_purl_type,
};

use super::conv::{eco_from_str, value_error};

fn purl_to_dict<'py>(py: Python<'py>, purl: &Purl) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("type", &purl.package_type)?;
    dict.set_item("namespace", &purl.namespace)?;
    dict.set_item("name", &purl.name)?;
    dict.set_item("version", &purl.version)?;
    dict.set_item("qualifiers", &purl.qualifiers)?;
    dict.set_item("subpath", &purl.subpath)?;
    dict.set_item("ecosystem", purl.ecosystem().map(Ecosystem::as_str))?;
    Ok(dict)
}

#[pyfunction]
pub(crate) fn parse_purl<'py>(py: Python<'py>, purl: &str) -> PyResult<Bound<'py, PyDict>> {
    let parsed = Purl::parse(purl).map_err(value_error)?;
    purl_to_dict(py, &parsed)
}

#[pyfunction(signature = (package_type, name, version = None, namespace = None, qualifiers = None, subpath = None))]
pub(crate) fn build_purl(
    package_type: &str,
    name: &str,
    version: Option<&str>,
    namespace: Option<&str>,
    qualifiers: Option<&str>,
    subpath: Option<&str>,
) -> PyResult<String> {
    if package_type.trim().is_empty() || name.trim().is_empty() {
        return Err(value_error("package_type and name are required"));
    }
    let package_type = package_type.to_ascii_lowercase();
    validate_purl_type(&package_type).map_err(value_error)?;
    let purl = Purl {
        package_type,
        namespace: namespace.map(str::to_string),
        name: name.to_string(),
        version: version.map(str::to_string),
        qualifiers: qualifiers.map(str::to_string),
        subpath: subpath.map(str::to_string),
    };
    Ok(purl.to_purl())
}

#[pyfunction]
pub(crate) fn purl_ecosystem(purl: &str) -> PyResult<Option<&'static str>> {
    let parsed = Purl::parse(purl).map_err(value_error)?;
    Ok(parsed.ecosystem().map(Ecosystem::as_str))
}

#[pyfunction]
pub(crate) fn vers_contains(vers: &str, version: &str) -> PyResult<bool> {
    let parsed = Vers::parse(vers).map_err(value_error)?;
    parsed.contains(version).map_err(value_error)
}

#[pyfunction(signature = (ecosystem, range))]
pub(crate) fn build_vers(ecosystem: &str, range: &str) -> PyResult<String> {
    let eco = eco_from_str(ecosystem)?;
    let vers = Vers::new(eco, range).map_err(value_error)?;
    Ok(vers.to_vers())
}

/// Resolve the ecosystem name of an OSV record (`Debian:11`, `PyPI`, `Go`) to
/// the anyver mode that orders its versions. Unrecognised names are an error.
#[pyfunction]
pub(crate) fn osv_ecosystem(name: &str) -> PyResult<&'static str> {
    resolve_osv_ecosystem(name).map(Ecosystem::as_str).map_err(value_error)
}

#[pyfunction(signature = (version, affected, ecosystem = None))]
pub(crate) fn osv_affected(
    version: &str,
    affected: &Bound<'_, PyDict>,
    ecosystem: Option<&str>,
) -> PyResult<bool> {
    let mut budget = Budget::default();
    budget.field(version)?;
    if let Some(name) = ecosystem {
        budget.field(name)?;
    }
    let explicit = ecosystem.map(eco_from_str).transpose()?;
    let mut record = OsvRecord::default();
    if explicit.is_none() {
        record.package = package_ecosystem(affected, &mut budget)?;
    }
    if let Some(obj) = affected.get_item("versions")? {
        let versions = obj.cast::<PyList>()?;
        budget.items(versions.len())?;
        for entry in versions {
            record.versions.push(budget.string(&entry)?);
        }
    }
    if let Some(obj) = affected.get_item("ranges")? {
        let ranges = obj.cast::<PyList>()?;
        budget.items(ranges.len())?;
        for item in ranges {
            let range = item.cast::<PyDict>()?;
            let kind =
                range.get_item("type")?.map(|v| budget.string(&v)).transpose()?.unwrap_or_default();
            if kind.eq_ignore_ascii_case("git") {
                continue;
            }
            record.ranges.push(OsvRange {
                semver: kind.eq_ignore_ascii_case("semver"),
                events: osv_events(range, &mut budget)?,
            });
        }
    }
    affected.py().detach(|| record.affected(version, explicit)).map_err(value_error)
}

/// Bound aggregate work before allocating Rust copies of Python lists/strings.
#[derive(Default)]
struct Budget {
    items: usize,
    bytes: usize,
}

impl Budget {
    fn items(&mut self, count: usize) -> PyResult<()> {
        self.items = self.items.saturating_add(count);
        if self.items > MAX_OSV_ITEMS {
            return Err(value_error("OSV record exceeds 65536 entries"));
        }
        Ok(())
    }

    fn field(&mut self, value: &str) -> PyResult<()> {
        if value.len() > MAX_OSV_FIELD {
            return Err(value_error("OSV field exceeds 4096 bytes"));
        }
        self.bytes += value.len();
        if self.bytes > MAX_OSV_BYTES {
            return Err(value_error("OSV record exceeds 4 MiB"));
        }
        Ok(())
    }

    fn string(&mut self, obj: &Bound<'_, PyAny>) -> PyResult<String> {
        let value = obj.extract::<&str>()?;
        self.field(value)?;
        Ok(value.to_owned())
    }
}

/// The `affected.package.ecosystem` value of an OSV record, when it has one.
fn package_ecosystem(
    affected: &Bound<'_, PyDict>,
    budget: &mut Budget,
) -> PyResult<Option<String>> {
    let Some(package) = affected.get_item("package")? else {
        return Ok(None);
    };
    let package = package.cast::<PyDict>()?;
    match package.get_item("ecosystem")? {
        Some(value) => Ok(Some(budget.string(&value)?)),
        None => Ok(None),
    }
}

/// Read the `events` list of one OSV range.
fn osv_events(range: &Bound<'_, PyDict>, budget: &mut Budget) -> PyResult<Vec<OsvEvent>> {
    let Some(events_obj) = range.get_item("events")? else {
        return Ok(Vec::new());
    };
    let events = events_obj.cast::<PyList>()?;
    budget.items(events.len())?;
    let mut out = Vec::with_capacity(events.len());
    for item in events {
        let event = item.cast::<PyDict>()?;
        let start = out.len();
        for (key, build) in [
            ("limit", OsvEvent::Limit as fn(String) -> OsvEvent),
            ("introduced", OsvEvent::Introduced),
            ("fixed", OsvEvent::Fixed),
            ("last_affected", OsvEvent::LastAffected),
        ] {
            if let Some(value) = event.get_item(key)? {
                if out.len() > start {
                    budget.items(1)?;
                }
                out.push(build(budget.string(&value)?));
            }
        }
    }
    Ok(out)
}
