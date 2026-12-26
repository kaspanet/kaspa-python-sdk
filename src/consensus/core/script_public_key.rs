use crate::types::PyBinary;
use kaspa_consensus_core::tx::ScriptPublicKey;
use kaspa_utils::hex::FromHex;
use pyo3::{exceptions::PyException, prelude::*, types::PyBytes};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};
use std::str::FromStr;

/// A script public key.
///
/// Represents the locking conditions for an output. This script defines
/// the conditions that must be met to spend the associated funds.
#[gen_stub_pyclass]
#[pyclass(name = "ScriptPublicKey", from_py_object, eq)]
#[derive(Clone, PartialEq)]
pub struct PyScriptPublicKey(ScriptPublicKey);

#[gen_stub_pymethods]
#[pymethods]
impl PyScriptPublicKey {
    /// Create a new script public key.
    ///
    /// Args:
    ///     version: The script version number.
    ///     script: The script bytes.
    ///
    /// Returns:
    ///     ScriptPublicKey: A new ScriptPublicKey instance.
    #[new]
    pub fn constructor(
        version: u16,
        #[gen_stub(override_type(type_repr = "str | bytes | list[int]"))] script: PyBinary,
    ) -> PyResult<Self> {
        let inner = ScriptPublicKey::new(version, script.data.into());
        Ok(Self(inner))
    }

    /// The version number.
    #[getter]
    pub fn get_version(&self) -> u16 {
        self.0.version()
    }

    /// The script bytes as a hex string.
    #[getter]
    pub fn get_script(&self) -> String {
        self.0.script_as_hex()
    }

    /// The string representation.
    ///
    /// Returns:
    ///     str: The address as a hex string
    pub fn __str__(&self) -> String {
        self.0.script_as_hex()
    }

    /// The byte representation.
    ///
    /// Returns:
    ///     bytes: The raw script bytes.
    pub fn __bytes__<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.0.script())
    }

    /// The detailed string representation.
    ///
    /// Returns:
    ///     str: The ScriptPublicKey as a repr string.
    pub fn __repr__(&self) -> String {
        format!(
            "ScriptPublicKey(version={}, script='{}')",
            self.0.version(),
            self.0.script_as_hex()
        )
    }
}

impl From<PyScriptPublicKey> for ScriptPublicKey {
    fn from(value: PyScriptPublicKey) -> Self {
        value.0
    }
}

impl From<ScriptPublicKey> for PyScriptPublicKey {
    fn from(value: ScriptPublicKey) -> Self {
        Self(value)
    }
}

impl FromHex for PyScriptPublicKey {
    type Error = PyErr;

    fn from_hex(hex_str: &str) -> Result<Self, Self::Error> {
        let inner = ScriptPublicKey::from_str(hex_str)
            .map_err(|err| PyException::new_err(err.to_string()))?;
        Ok(Self(inner))
    }
}
