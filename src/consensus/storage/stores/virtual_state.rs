use super::utxo_set::{PyDbUtxoSetStore, UtxoSetKind};
use crate::consensus::storage::StorageHandle;
use crate::traits::TryToPyDict;
use kaspa_consensus::model::stores::virtual_state::VirtualStateStoreReader;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

/// The stores describing the virtual block: its state and UTXO set.
#[gen_stub_pyclass]
#[pyclass(name = "VirtualStores")]
pub struct PyVirtualStores(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyVirtualStores {
    /// The virtual state.
    #[getter]
    pub fn get_state(&self) -> PyDbVirtualStateStore {
        PyDbVirtualStateStore(self.0.clone())
    }

    /// The virtual UTXO set, i.e. the current UTXO set of the node.
    #[getter]
    pub fn get_utxo_set(&self) -> PyDbUtxoSetStore {
        PyDbUtxoSetStore::new(self.0.clone(), UtxoSetKind::Virtual)
    }
}

/// Read-only access to the virtual state store.
#[gen_stub_pyclass]
#[pyclass(name = "DbVirtualStateStore")]
pub struct PyDbVirtualStateStore(pub StorageHandle);

#[gen_stub_pymethods]
#[pymethods]
impl PyDbVirtualStateStore {
    /// Get the virtual state.
    ///
    /// Returns:
    ///     dict: A dict with keys `parents`, `ghostdagData`,
    ///         `daaScore`, `bits`, `pastMedianTime`, `utxoDiff`,
    ///         `seqCommit`, `mergesetRewards` and `mergesetNonDaa`.
    ///
    /// Raises:
    ///     ConsensusStorageStoreError: If the database read fails.
    pub fn get<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let state = self.0.read(py, |s| s.virtual_stores.read().state.get())?;
        state.try_to_pydict(py)
    }
}
