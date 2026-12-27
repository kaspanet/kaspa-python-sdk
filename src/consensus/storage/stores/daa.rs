use crate::consensus::storage::StorageHandle;
use crate::consensus::storage::convert::hashes_to_strings;
use crate::crypto::hashes::PyHash;
use kaspa_consensus::model::stores::daa::DaaStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the DAA excluded blocks store.
#[gen_stub_pyclass]
#[pyclass(name = "DbDaaStore")]
pub struct PyDbDaaStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbDaaStore {
    /// Get the mergeset blocks of a block that are excluded from its DAA
    /// window.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     list[str]: The excluded block hashes, in no particular order.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get_mergeset_non_daa(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Vec<String>> {
        let hash = hash.into();
        let non_daa = self
            .0
            .read(py, move |s| s.daa_excluded_store.get_mergeset_non_daa(hash))?;
        Ok(hashes_to_strings(non_daa.iter()))
    }
}
