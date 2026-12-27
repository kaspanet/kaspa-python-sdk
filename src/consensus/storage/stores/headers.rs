use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use crate::traits::TryToPyDict;
use kaspa_consensus::model::stores::headers::HeaderStoreReader;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the block headers store.
///
/// Headers are kept for all blocks above the pruning point, for the
/// pruning proof, and for past pruning points.
#[gen_stub_pyclass]
#[pyclass(name = "DbHeadersStore")]
pub struct PyDbHeadersStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbHeadersStore {
    /// Check if a header exists for a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     bool: True if the store holds the block's header.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn has(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<bool> {
        let hash = hash.into();
        self.0.read(py, move |s| s.headers_store.has(hash))
    }

    /// Get a block header.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     dict: The header, in the same format as RPC headers.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_header<'py>(
        &self,
        py: Python<'py>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Bound<'py, PyDict>> {
        let hash = hash.into();
        let header = self.0.read(py, move |s| s.headers_store.get_header(hash))?;
        header.try_to_pydict(py)
    }

    /// Get the compact header data of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     dict: The `daaScore`, `timestamp`, `bits` and `blueScore` of
    ///         the header.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_compact_header_data<'py>(
        &self,
        py: Python<'py>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Bound<'py, PyDict>> {
        let hash = hash.into();
        let data = self
            .0
            .read(py, move |s| s.headers_store.get_compact_header_data(hash))?;
        data.try_to_pydict(py)
    }

    /// Get the DAA score of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     int: The DAA score.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_daa_score(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<u64> {
        let hash = hash.into();
        self.0
            .read(py, move |s| s.headers_store.get_daa_score(hash))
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
            .read(py, move |s| s.headers_store.get_blue_score(hash))
    }

    /// Get the timestamp of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     int: The timestamp in milliseconds.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_timestamp(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<u64> {
        let hash = hash.into();
        self.0
            .read(py, move |s| s.headers_store.get_timestamp(hash))
    }

    /// Get the difficulty bits of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     int: The compact difficulty target.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_bits(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<u32> {
        let hash = hash.into();
        self.0.read(py, move |s| s.headers_store.get_bits(hash))
    }
}
