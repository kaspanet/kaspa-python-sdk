use crate::consensus::client::outpoint::PyTransactionOutpoint;
use crate::consensus::storage::StorageHandle;
use crate::consensus::storage::convert::UtxoPair;
use crate::traits::TryToPyDict;
use kaspa_consensus::consensus::storage::ConsensusStorage;
use kaspa_consensus::model::stores::utxo_set::{DbUtxoSetStore, UtxoSetStoreReader};
use kaspa_consensus_core::tx::TransactionOutpoint;
use kaspa_database::prelude::{StoreError, StoreResult};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// Which of the UTXO sets held by the consensus storage a store reads.
#[derive(Clone, Copy)]
pub enum UtxoSetKind {
    Virtual,
    Pruning,
}

/// Read-only access to a UTXO set store.
#[gen_stub_pyclass]
#[pyclass(name = "DbUtxoSetStore")]
pub struct PyDbUtxoSetStore {
    handle: StorageHandle,
    kind: UtxoSetKind,
}

impl PyDbUtxoSetStore {
    pub fn new(handle: StorageHandle, kind: UtxoSetKind) -> Self {
        Self { handle, kind }
    }
}

/// Runs `f` on the UTXO set store selected by `kind`.
fn with_utxo_set<T>(
    storage: &ConsensusStorage,
    kind: UtxoSetKind,
    f: impl FnOnce(&DbUtxoSetStore) -> StoreResult<T>,
) -> StoreResult<T> {
    match kind {
        UtxoSetKind::Virtual => f(&storage.virtual_stores.read().utxo_set),
        UtxoSetKind::Pruning => f(&storage.pruning_meta_stores.read().utxo_set),
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyDbUtxoSetStore {
    /// Get the UTXO entry of an outpoint.
    ///
    /// Args:
    ///     outpoint: The transaction outpoint.
    ///
    /// Returns:
    ///     dict: The UTXO entry, in the same format as RPC UTXO entries.
    ///
    /// Raises:
    ///     ConsensusStorageKeyNotFoundError: If the outpoint is not in the
    ///         UTXO set.
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get<'py>(
        &self,
        py: Python<'py>,
        outpoint: PyTransactionOutpoint,
    ) -> PyResult<Bound<'py, PyDict>> {
        let kind = self.kind;
        let outpoint: TransactionOutpoint =
            kaspa_consensus_client::TransactionOutpoint::from(outpoint).into();
        let entry = self.handle.read(py, move |s| {
            with_utxo_set(s, kind, |utxo_set| {
                UtxoSetStoreReader::get(utxo_set, &outpoint)
            })
        })?;
        entry.try_to_pydict(py)
    }

    /// Read a page of the UTXO set, in store key order.
    ///
    /// To page through the whole set, pass the last outpoint of each page
    /// as `from_outpoint` of the next call, with `skip_first=True`.
    ///
    /// Args:
    ///     from_outpoint: The outpoint to start from, or None to start from
    ///         the beginning.
    ///     limit: The maximum number of entries to return.
    ///     skip_first: Skip the first entry found (default: False).
    ///
    /// Returns:
    ///     list[dict]: Dicts with keys `outpoint` and `utxoEntry`. Empty
    ///         once the end of the set is reached.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    #[pyo3(signature = (from_outpoint=None, limit=1000, skip_first=false))]
    pub fn seek_iterator<'py>(
        &self,
        py: Python<'py>,
        from_outpoint: Option<PyTransactionOutpoint>,
        limit: usize,
        skip_first: bool,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let kind = self.kind;
        let from_outpoint: Option<TransactionOutpoint> = from_outpoint
            .map(|outpoint| kaspa_consensus_client::TransactionOutpoint::from(outpoint).into());
        let pairs = self.handle.read(py, move |s| {
            with_utxo_set(s, kind, |utxo_set| {
                utxo_set
                    .seek_iterator(from_outpoint, limit, skip_first)
                    .map(|result| {
                        let (outpoint, entry) =
                            result.map_err(|err| StoreError::DataInconsistency(err.to_string()))?;
                        Ok(UtxoPair::new(outpoint, entry))
                    })
                    .collect::<StoreResult<Vec<_>>>()
            })
        })?;
        pairs.iter().map(|pair| pair.try_to_pydict(py)).collect()
    }
}
