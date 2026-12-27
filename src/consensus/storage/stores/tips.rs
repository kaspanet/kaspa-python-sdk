use crate::consensus::storage::StorageHandle;
use crate::consensus::storage::convert::hashes_to_strings;
use kaspa_consensus::model::stores::tips::TipsStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to a DAG tips store.
#[gen_stub_pyclass]
#[pyclass(name = "DbTipsStore")]
pub struct PyDbTipsStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbTipsStore {
    /// Get the DAG tips.
    ///
    /// Returns:
    ///     list[str]: The tip block hashes, in no particular order.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get(&self, py: Python<'_>) -> PyResult<Vec<String>> {
        self.0.read(py, |s| {
            let body_tips_store = s.body_tips_store.read();
            let tips = body_tips_store.get()?;
            Ok(hashes_to_strings(tips.read().iter()))
        })
    }
}
