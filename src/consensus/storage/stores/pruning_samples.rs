use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use kaspa_consensus::model::stores::pruning_samples::PruningSamplesStoreReader;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the pruning samples store.
#[gen_stub_pyclass]
#[pyclass(name = "DbPruningSamplesStore")]
pub struct PyDbPruningSamplesStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbPruningSamplesStore {
    /// Get the pruning sample from the point of view of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     str: The pruning sample block hash.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn pruning_sample_from_pov(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<String> {
        let hash = hash.into();
        let sample = self.0.read(py, move |s| {
            s.pruning_samples_store.pruning_sample_from_pov(hash)
        })?;
        Ok(sample.to_string())
    }
}
