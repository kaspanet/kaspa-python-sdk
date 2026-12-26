use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use kaspa_consensus::model::stores::statuses::StatusesStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the block statuses store.
#[gen_stub_pyclass]
#[pyclass(name = "DbStatusesStore")]
pub struct PyDbStatusesStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbStatusesStore {
    /// Check if a status exists for a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     bool: True if the store holds the block's status.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn has(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<bool> {
        let hash = hash.into();
        self.0.read(py, move |s| s.statuses_store.read().has(hash))
    }

    /// Get the status of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     str: One of `StatusInvalid`, `StatusUTXOValid`,
    ///         `StatusUTXOPendingVerification`,
    ///         `StatusDisqualifiedFromChain` or `StatusHeaderOnly`.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<String> {
        let hash = hash.into();
        let status = self
            .0
            .read(py, move |s| s.statuses_store.read().get(hash))?;
        Ok(format!("{status:?}"))
    }
}
