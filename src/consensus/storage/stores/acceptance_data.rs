use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use crate::traits::TryToPyDict;
use kaspa_consensus::model::stores::acceptance_data::AcceptanceDataStoreReader;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the acceptance data store.
///
/// Acceptance data exists for chain blocks: it lists, per merged block, the
/// transactions the chain block accepted.
#[gen_stub_pyclass]
#[pyclass(name = "DbAcceptanceDataStore")]
pub struct PyDbAcceptanceDataStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbAcceptanceDataStore {
    /// Get the acceptance data of a chain block.
    ///
    /// Args:
    ///     hash: The chain block hash.
    ///
    /// Returns:
    ///     list[dict]: One entry per merged block, in merge order, with keys
    ///         `blockHash` and `acceptedTransactions` (a list of dicts
    ///         with keys `transactionId` and `indexWithinBlock`).
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the store has no such block.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get<'py>(
        &self,
        py: Python<'py>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let hash = hash.into();
        let acceptance_data = self
            .0
            .read(py, move |s| s.acceptance_data_store.get(hash))?;
        acceptance_data
            .iter()
            .map(|mergeset_block| mergeset_block.try_to_pydict(py))
            .collect()
    }
}
