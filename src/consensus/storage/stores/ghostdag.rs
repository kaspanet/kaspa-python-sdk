use crate::consensus::storage::StorageHandle;
use crate::consensus::storage::convert::{blue_work_to_py, hashes_to_strings};
use crate::crypto::hashes::PyHash;
use crate::traits::TryToPyDict;
use kaspa_consensus::model::stores::ghostdag::GhostdagStoreReader;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};
use std::collections::HashMap;

/// Read-only access to the (level 0) GHOSTDAG data store.
#[gen_stub_pyclass]
#[pyclass(name = "DbGhostdagStore")]
pub struct PyDbGhostdagStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbGhostdagStore {
    /// Check if GHOSTDAG data exists for a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     bool: True if the store holds the block's GHOSTDAG data.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn has(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<bool> {
        let hash = hash.into();
        self.0.read(py, move |s| s.ghostdag_store.has(hash))
    }

    /// Get the full GHOSTDAG data of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     dict: A dict with keys `blueScore`, `blueWork`,
    ///         `selectedParent`, `mergesetBlues`, `mergesetReds` and
    ///         `bluesAnticoneSizes` (block hash to anticone size).
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_data<'py>(
        &self,
        py: Python<'py>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Bound<'py, PyDict>> {
        let hash = hash.into();
        let data = self.0.read(py, move |s| s.ghostdag_store.get_data(hash))?;
        data.try_to_pydict(py)
    }

    /// Get the blue score of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     int: The blue score.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_blue_score(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<u64> {
        let hash = hash.into();
        self.0
            .read(py, move |s| s.ghostdag_store.get_blue_score(hash))
    }

    /// Get the blue work of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     str: The blue work as a hex string, as in RPC headers.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    #[gen_stub(override_return_type(type_repr = "str"))]
    pub fn get_blue_work<'py>(
        &self,
        py: Python<'py>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Bound<'py, PyAny>> {
        let hash = hash.into();
        let blue_work = self
            .0
            .read(py, move |s| s.ghostdag_store.get_blue_work(hash))?;
        blue_work_to_py(py, &blue_work)
    }

    /// Get the selected parent of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     str: The selected parent block hash.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_selected_parent(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<String> {
        let hash = hash.into();
        let selected_parent = self
            .0
            .read(py, move |s| s.ghostdag_store.get_selected_parent(hash))?;
        Ok(selected_parent.to_string())
    }

    /// Get the blue blocks in the mergeset of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     list[str]: The mergeset blues, the selected parent first.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_mergeset_blues(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Vec<String>> {
        let hash = hash.into();
        let blues = self
            .0
            .read(py, move |s| s.ghostdag_store.get_mergeset_blues(hash))?;
        Ok(hashes_to_strings(blues.iter()))
    }

    /// Get the red blocks in the mergeset of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     list[str]: The mergeset reds.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_mergeset_reds(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Vec<String>> {
        let hash = hash.into();
        let reds = self
            .0
            .read(py, move |s| s.ghostdag_store.get_mergeset_reds(hash))?;
        Ok(hashes_to_strings(reds.iter()))
    }

    /// Get the anticone sizes of the blues of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     dict[str, int]: Blue block hash to the size of its blue anticone.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_blues_anticone_sizes(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<HashMap<String, u16>> {
        let hash = hash.into();
        let sizes = self
            .0
            .read(py, move |s| s.ghostdag_store.get_blues_anticone_sizes(hash))?;
        Ok(sizes
            .iter()
            .map(|(hash, size)| (hash.to_string(), *size))
            .collect())
    }
}
