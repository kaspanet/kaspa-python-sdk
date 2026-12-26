use crate::consensus::storage::StorageHandle;
use kaspa_consensus::model::stores::past_pruning_points::PastPruningPointsStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the past pruning points store.
#[gen_stub_pyclass]
#[pyclass(name = "DbPastPruningPointsStore")]
pub struct PyDbPastPruningPointsStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbPastPruningPointsStore {
    /// Get a past pruning point.
    ///
    /// Args:
    ///     index: The pruning point index.
    ///
    /// Returns:
    ///     str: The block hash of the pruning point at the index.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such index.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get(&self, py: Python<'_>, index: u64) -> PyResult<String> {
        let hash = self
            .0
            .read(py, move |s| s.past_pruning_points_store.get(index))?;
        Ok(hash.to_string())
    }
}
