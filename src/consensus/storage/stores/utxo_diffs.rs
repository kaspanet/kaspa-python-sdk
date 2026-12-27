use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use crate::traits::TryToPyDict;
use kaspa_consensus::model::stores::utxo_diffs::UtxoDiffsStoreReader;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the UTXO diffs store.
///
/// Holds, for chain blocks, the UTXO diff between the block's UTXO state
/// and that of its selected parent.
#[gen_stub_pyclass]
#[pyclass(name = "DbUtxoDiffsStore")]
pub struct PyDbUtxoDiffsStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbUtxoDiffsStore {
    /// Get the UTXO diff of a chain block.
    ///
    /// Args:
    ///     hash: The chain block hash.
    ///
    /// Returns:
    ///     dict: A dict with keys `add` and `remove`, each a list of
    ///         dicts with keys `outpoint` and `utxoEntry`.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get<'py>(
        &self,
        py: Python<'py>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Bound<'py, PyDict>> {
        let hash = hash.into();
        let utxo_diff = self.0.read(py, move |s| s.utxo_diffs_store.get(hash))?;
        utxo_diff.try_to_pydict(py)
    }
}
