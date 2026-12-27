use crate::consensus::storage::StorageHandle;
use crate::traits::TryToPyDict;
use kaspa_consensus::model::stores::headers_selected_tip::HeadersSelectedTipStoreReader;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the headers selected tip store.
#[gen_stub_pyclass]
#[pyclass(name = "DbHeadersSelectedTipStore")]
pub struct PyDbHeadersSelectedTipStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbHeadersSelectedTipStore {
    /// Get the selected tip among headers.
    ///
    /// Returns:
    ///     dict: A dict with keys `hash` and `blueWork`.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let tip = self
            .0
            .read(py, |s| s.headers_selected_tip_store.read().get())?;
        tip.try_to_pydict(py)
    }
}
