use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use kaspa_consensus::model::stores::selected_chain::SelectedChainStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the selected chain store.
///
/// Indexes the selected (virtual) chain by position, from the pruning
/// point up to the sink.
#[gen_stub_pyclass]
#[pyclass(name = "DbSelectedChainStore")]
pub struct PyDbSelectedChainStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbSelectedChainStore {
    /// Get the chain index of a chain block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     int: The index of the block in the selected chain.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the block is not a chain
    ///         block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_by_hash(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<u64> {
        let hash = hash.into();
        self.0
            .read(py, move |s| s.selected_chain_store.read().get_by_hash(hash))
    }

    /// Get the chain block at an index.
    ///
    /// Args:
    ///     index: The index in the selected chain.
    ///
    /// Returns:
    ///     str: The chain block hash.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the chain has no such index.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_by_index(&self, py: Python<'_>, index: u64) -> PyResult<String> {
        let hash = self.0.read(py, move |s| {
            s.selected_chain_store.read().get_by_index(index)
        })?;
        Ok(hash.to_string())
    }

    /// Get the tip of the selected chain.
    ///
    /// Returns:
    ///     tuple[int, str]: The index and hash of the highest chain block.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_tip(&self, py: Python<'_>) -> PyResult<(u64, String)> {
        let (index, hash) = self
            .0
            .read(py, |s| s.selected_chain_store.read().get_tip())?;
        Ok((index, hash.to_string()))
    }
}
