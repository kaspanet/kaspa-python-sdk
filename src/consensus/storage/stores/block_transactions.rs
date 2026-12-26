use crate::consensus::storage::StorageHandle;
use crate::crypto::hashes::PyHash;
use crate::traits::TryToPyDict;
use kaspa_consensus::model::stores::block_transactions::BlockTransactionsStoreReader;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Read-only access to the block transactions (block bodies) store.
///
/// Bodies are kept for blocks above the pruning point (or the retention
/// root, on nodes retaining more history).
#[gen_stub_pyclass]
#[pyclass(name = "DbBlockTransactionsStore")]
pub struct PyDbBlockTransactionsStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbBlockTransactionsStore {
    /// Check if the transactions of a block exist.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     bool: True if the store holds the block's transactions.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn has(
        &self,
        py: Python<'_>,
        #[gen_stub(override_type(type_repr = "Hash | str"))] hash: PyHash,
    ) -> PyResult<bool> {
        let hash = hash.into();
        self.0
            .read(py, move |s| s.block_transactions_store.has(hash))
    }

    /// Get the transactions of a block.
    ///
    /// Args:
    ///     hash: The block hash.
    ///
    /// Returns:
    ///     list[dict]: The block's transactions in block order, in the same
    ///         format as RPC transactions (without `verboseData`), each
    ///         with an additional `id` key holding the transaction ID.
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
        let transactions = self
            .0
            .read(py, move |s| s.block_transactions_store.get(hash))?;
        transactions.iter().map(|tx| tx.try_to_pydict(py)).collect()
    }
}
