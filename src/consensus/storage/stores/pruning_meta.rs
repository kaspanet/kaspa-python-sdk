use super::utxo_set::{PyDbUtxoSetStore, UtxoSetKind};
use crate::consensus::storage::StorageHandle;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// The pruning point UTXO set and the metadata tracking its state.
#[gen_stub_pyclass]
#[pyclass(name = "PruningMetaStores")]
pub struct PyPruningMetaStores(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyPruningMetaStores {
    /// The pruning point UTXO set, i.e. the UTXO set as of
    /// `utxoset_position`.
    #[getter]
    pub fn get_utxo_set(&self) -> PyDbUtxoSetStore {
        PyDbUtxoSetStore::new(self.0.clone(), UtxoSetKind::Pruning)
    }

    /// Get the block the pruning point UTXO set is positioned at.
    ///
    /// Equals the pruning point unless the UTXO set is being advanced.
    ///
    /// Returns:
    ///     str: The block hash.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn utxoset_position(&self, py: Python<'_>) -> PyResult<String> {
        let hash = self
            .0
            .read(py, |s| s.pruning_meta_stores.read().utxoset_position())?;
        Ok(hash.to_string())
    }
}
