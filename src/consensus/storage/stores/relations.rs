use crate::consensus::storage::StorageHandle;
use crate::consensus::storage::convert::hashes_to_strings;
use crate::crypto::hashes::PyHash;
use kaspa_consensus::model::stores::relations::RelationsStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the (level 0) block relations store.
#[gen_stub_pyclass]
#[pyclass(name = "DbRelationsStore")]
pub struct PyDbRelationsStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbRelationsStore {
    /// Check if relations exist for a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     bool: True if the store holds the block's relations.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn has(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<bool> {
        let hash = hash.into();
        self.0.read(py, move |s| s.relations_store.read().has(hash))
    }

    /// Get the parents of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     list[str]: The parent block hashes.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_parents(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Vec<String>> {
        let hash = hash.into();
        let parents = self
            .0
            .read(py, move |s| s.relations_store.read().get_parents(hash))?;
        Ok(hashes_to_strings(parents.iter()))
    }

    /// Get the children of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     list[str]: The child block hashes, in no particular order.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_children(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Vec<String>> {
        let hash = hash.into();
        self.0.read(py, move |s| {
            let relations_store = s.relations_store.read();
            let children = relations_store.get_children(hash)?;
            Ok(hashes_to_strings(children.read().iter()))
        })
    }
}
