use crate::consensus::storage::StorageHandle;
use kaspa_consensus::model::stores::pruning::PruningStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the pruning point store.
#[gen_stub_pyclass]
#[pyclass(name = "DbPruningStore")]
pub struct PyDbPruningStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbPruningStore {
    /// Get the current pruning point.
    ///
    /// Returns:
    ///     str: The pruning point block hash.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn pruning_point(&self, py: Python<'_>) -> PyResult<String> {
        let hash = self
            .0
            .read(py, |s| s.pruning_point_store.read().pruning_point())?;
        Ok(hash.to_string())
    }

    /// Get the index of the current pruning point.
    ///
    /// Returns:
    ///     int: The index of the pruning point among past pruning points.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn pruning_point_index(&self, py: Python<'_>) -> PyResult<u64> {
        self.0
            .read(py, |s| s.pruning_point_store.read().pruning_point_index())
    }

    /// Get the current pruning point and its index.
    ///
    /// Returns:
    ///     tuple[str, int]: The pruning point block hash and its index.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn pruning_point_and_index(&self, py: Python<'_>) -> PyResult<(String, u64)> {
        let (hash, index) = self.0.read(py, |s| {
            s.pruning_point_store.read().pruning_point_and_index()
        })?;
        Ok((hash.to_string(), index))
    }

    /// Get the retention period root.
    ///
    /// This is the point after which data is fully held: history is
    /// consecutive from this block up to virtual.
    ///
    /// Returns:
    ///     str: The retention period root block hash.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn retention_period_root(&self, py: Python<'_>) -> PyResult<String> {
        let hash = self
            .0
            .read(py, |s| s.pruning_point_store.read().retention_period_root())?;
        Ok(hash.to_string())
    }

    /// Get the retention checkpoint.
    ///
    /// Equals the retention period root unless a pruning cycle is in
    /// progress (or was interrupted).
    ///
    /// Returns:
    ///     str: The retention checkpoint block hash.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn retention_checkpoint(&self, py: Python<'_>) -> PyResult<String> {
        let hash = self
            .0
            .read(py, |s| s.pruning_point_store.read().retention_checkpoint())?;
        Ok(hash.to_string())
    }
}
