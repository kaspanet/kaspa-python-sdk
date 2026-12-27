use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use kaspa_consensus::model::stores::depth::DepthStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the block depth store.
#[gen_stub_pyclass]
#[pyclass(name = "DbDepthStore")]
pub struct PyDbDepthStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbDepthStore {
    /// Get the merge depth root of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     str: The merge depth root block hash.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn merge_depth_root(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<String> {
        let hash = hash.into();
        let root = self
            .0
            .read(py, move |s| s.depth_store.merge_depth_root(hash))?;
        Ok(root.to_string())
    }

    /// Get the finality point of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     str: The finality point block hash.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn finality_point(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<String> {
        let hash = hash.into();
        let point = self
            .0
            .read(py, move |s| s.depth_store.finality_point(hash))?;
        Ok(point.to_string())
    }
}
