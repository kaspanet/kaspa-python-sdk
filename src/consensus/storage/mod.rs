//! Read-only access to a kaspad consensus database (RocksDB).
//!
//! Wraps rusty-kaspa's `ConsensusStorage`, the struct holding every
//! consensus store, so Python reads go through the node's own store
//! implementations (key prefixes, serialization, legacy row fallbacks).

pub mod convert;
pub mod error;
pub mod stores;

use crate::consensus::core::network::PyNetworkId;
use crate::error::IntoPyResult;
use error::NativeError;
use kaspa_consensus::{
    consensus::{
        factory::{LATEST_DB_VERSION, MultiConsensusManagementStore},
        storage::ConsensusStorage,
    },
    model::stores::{
        DB,
        past_pruning_points::PastPruningPointsStoreReader,
        reachability::{DbReachabilityStore, ReachabilityStoreReader},
        relations::{DbRelationsStore, RelationsStoreReader},
    },
};
use kaspa_consensus_core::{
    blockhash::ORIGIN,
    config::{ConfigBuilder, params::Params},
    network::{NetworkId, NetworkType},
};
use kaspa_database::{
    prelude::{CachePolicy, ConnBuilder, StoreResult},
    registry::DatabaseStorePrefixes,
};
use kaspa_utils::fd_budget;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, RwLock},
};
use stores::*;

/// Directory of the meta database within a kaspad data directory.
const META_DB: &str = "meta";

/// Directory holding the consensus databases within a kaspad data directory.
const CONSENSUS_DB: &str = "consensus";

/// File descriptor budget for the (tiny) meta database.
const META_FILES_LIMIT: i32 = 16;

/// Default file descriptor budget for the consensus database.
const DEFAULT_FILES_LIMIT: i32 = 128;

/// Default scale applied to the store cache budgets. The node's full-size
/// caches add up to roughly 1GB, which a read-only client rarely needs.
const DEFAULT_RAM_SCALE: f64 = 0.1;

/// Smallest scale accepted for the store cache budgets. Below it some of
/// the node's caches get a capacity of zero, which they panic on.
const MIN_RAM_SCALE: f64 = 0.001;

/// Where the consensus database is located.
#[derive(Clone)]
enum Source {
    /// A kaspad data directory. The active consensus database is resolved
    /// through the meta database on every open.
    DataDir(PathBuf),
    /// A consensus database directory.
    ConsensusDbDir(PathBuf),
}

/// Opens the RocksDB instance at `path` in read-only mode.
fn open_readonly_db(path: PathBuf, files_limit: i32) -> Result<Arc<DB>, NativeError> {
    let display = path.display().to_string();
    ConnBuilder::default()
        .with_db_path(path)
        .with_files_limit(files_limit)
        .build_readonly()
        .map_err(|err| {
            let message = format!("failed to open database at {display}: {err}");
            // Told apart so `reopen` can release the current connection and retry
            if err.is::<fd_budget::Error>() {
                NativeError::OpenFdBudget(message)
            } else {
                NativeError::Open(message)
            }
        })
}

/// Resolves the active consensus database directory of a kaspad data directory.
fn active_consensus_db_dir(datadir: &Path) -> Result<PathBuf, NativeError> {
    let meta_db = open_readonly_db(datadir.join(META_DB), META_FILES_LIMIT)?;
    let store = MultiConsensusManagementStore::new_readonly(meta_db);

    let not_initialized = || {
        NativeError::NotInitialized(format!(
            "no active consensus found in data directory {}",
            datadir.display()
        ))
    };

    // The store layouts are those of the rusty-kaspa revision this SDK is
    // built against, so a database of any other version cannot be read
    let version = store.version().map_err(|err| match err.into() {
        NativeError::KeyNotFound(_) => not_initialized(),
        err => err,
    })?;
    if version != LATEST_DB_VERSION {
        return Err(NativeError::VersionMismatch {
            found: version,
            expected: LATEST_DB_VERSION,
        });
    }

    let dir_name = store
        .active_consensus_dir_name()?
        .ok_or_else(not_initialized)?;
    Ok(datadir.join(CONSENSUS_DB).join(dir_name))
}

/// Checks that the reachability stores hold the origin block.
///
/// `ConsensusStorage::new` initializes these stores when the origin is
/// missing, which is a write and so cannot be done on a read-only database.
fn is_initialized(db: &Arc<DB>) -> StoreResult<bool> {
    let reachability_store =
        DbReachabilityStore::new(db.clone(), CachePolicy::Empty, CachePolicy::Empty);
    let reachability_relations_store = DbRelationsStore::with_prefix(
        db.clone(),
        DatabaseStorePrefixes::ReachabilityRelations.as_ref(),
        CachePolicy::Empty,
        CachePolicy::Empty,
    );
    Ok(reachability_store.has(ORIGIN)? && reachability_relations_store.has(ORIGIN)?)
}

/// Opens the consensus storage described by `source`.
fn open_storage(
    source: &Source,
    network_id: NetworkId,
    ram_scale: f64,
    files_limit: i32,
) -> Result<(PathBuf, Arc<ConsensusStorage>), NativeError> {
    // `Params::from(NetworkId)` panics on these
    if network_id.network_type == NetworkType::Testnet && network_id.suffix != Some(10) {
        return Err(NativeError::Open(format!(
            "network {network_id} is not supported"
        )));
    }
    if !ram_scale.is_finite() || ram_scale < MIN_RAM_SCALE {
        return Err(NativeError::Open(format!(
            "`ram_scale` must be a number of at least {MIN_RAM_SCALE}"
        )));
    }
    // A negative limit means no limit to RocksDB
    if files_limit < 1 {
        return Err(NativeError::Open(
            "`files_limit` must be at least 1".to_string(),
        ));
    }

    let consensus_db_dir = match source {
        Source::DataDir(datadir) => active_consensus_db_dir(datadir)?,
        Source::ConsensusDbDir(dir) => dir.clone(),
    };

    let db = open_readonly_db(consensus_db_dir.clone(), files_limit)?;
    if !is_initialized(&db)? {
        return Err(NativeError::NotInitialized(format!(
            "database at {} is not an initialized consensus database",
            consensus_db_dir.display()
        )));
    }

    let params = Params::from(network_id);
    let genesis_hash = params.genesis.hash;
    let config = ConfigBuilder::new(params)
        .adjust_perf_params_to_consensus_params()
        .apply_args(|config| config.ram_scale = ram_scale)
        .build();
    let storage = ConsensusStorage::new(db, Arc::new(config));

    // The store layouts are the same on every network, so the database of
    // another network reads without errors. The first past pruning point
    // is always the genesis block, which identifies the network
    match storage.past_pruning_points_store.get(0) {
        Ok(hash) if hash != genesis_hash => {
            return Err(NativeError::Open(format!(
                "database at {} does not belong to network {network_id}: \
                 its genesis block is {hash}, expected {genesis_hash}",
                consensus_db_dir.display()
            )));
        }
        Ok(_) => {}
        Err(err) => match NativeError::from(err) {
            NativeError::KeyNotFound(_) => {}
            err => return Err(err),
        },
    }

    Ok((consensus_db_dir, storage))
}

/// Shared handle to an open consensus storage.
///
/// Every store class holds a clone, so closing or reopening the owning
/// `ConsensusStorage` is seen by all stores obtained from it.
#[derive(Clone)]
pub struct StorageHandle(Arc<RwLock<Option<Arc<ConsensusStorage>>>>);

impl StorageHandle {
    fn new(storage: Arc<ConsensusStorage>) -> Self {
        Self(Arc::new(RwLock::new(Some(storage))))
    }

    /// The open storage, if any.
    fn get(&self) -> Option<Arc<ConsensusStorage>> {
        self.0.read().unwrap().clone()
    }

    /// Replaces the open storage, returning the previous one.
    fn replace(&self, storage: Option<Arc<ConsensusStorage>>) -> Option<Arc<ConsensusStorage>> {
        std::mem::replace(&mut *self.0.write().unwrap(), storage)
    }

    /// The open storage, or a `ConsensusStorageClosedError`.
    pub fn storage(&self) -> PyResult<Arc<ConsensusStorage>> {
        self.get().ok_or(NativeError::Closed).into_py_result()
    }

    /// Runs a store read with the GIL released.
    pub fn read<T, F>(&self, py: Python<'_>, f: F) -> PyResult<T>
    where
        T: Send,
        F: FnOnce(&ConsensusStorage) -> StoreResult<T> + Send,
    {
        let storage = self.storage()?;
        py.detach(move || f(&storage)).into_py_result()
    }
}

/// Read-only access to the consensus database of a kaspad (rusty-kaspa) node.
///
/// Mirrors rusty-kaspa's `ConsensusStorage`: each attribute is one of the
/// node's consensus stores, exposing its read methods.
///
/// The database is opened in RocksDB read-only mode, so it can be read
/// while the node is running. A read-only connection is a snapshot taken
/// when it is opened: data written by the node afterwards is not visible
/// until `reopen` is called. While the node is running, compaction and
/// pruning may delete files a long-lived connection still refers to, which
/// surfaces as `ConsensusStorageStoreError`. Prefer short-lived connections
/// against a running node.
///
/// The database must have been written by a node whose database version
/// matches the rusty-kaspa revision this SDK release is built against.
///
/// Can be used as a context manager, which closes the storage on exit.
#[gen_stub_pyclass]
#[pyclass(name = "ConsensusStorage")]
pub struct PyConsensusStorage {
    handle: StorageHandle,
    source: Source,
    network_id: NetworkId,
    ram_scale: f64,
    files_limit: i32,
    consensus_db_dir: Mutex<PathBuf>,
}

impl PyConsensusStorage {
    fn open(
        py: Python<'_>,
        source: Source,
        network_id: PyNetworkId,
        ram_scale: Option<f64>,
        files_limit: Option<i32>,
    ) -> PyResult<Self> {
        let network_id = NetworkId::from(network_id);
        let ram_scale = ram_scale.unwrap_or(DEFAULT_RAM_SCALE);
        let files_limit = files_limit.unwrap_or(DEFAULT_FILES_LIMIT);

        let (consensus_db_dir, storage) = py
            .detach(|| open_storage(&source, network_id, ram_scale, files_limit))
            .into_py_result()?;

        Ok(Self {
            handle: StorageHandle::new(storage),
            source,
            network_id,
            ram_scale,
            files_limit,
            consensus_db_dir: Mutex::new(consensus_db_dir),
        })
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyConsensusStorage {
    /// Open the active consensus database of a kaspad data directory.
    ///
    /// Args:
    ///     datadir: The node's data directory, holding the `meta` and
    ///         `consensus` directories (by default
    ///         `~/.rusty-kaspa/kaspa-<network>/datadir`).
    ///     network_id: The network the node runs on.
    ///     ram_scale: Scale applied to the store cache budgets, which add up
    ///         to roughly 1GB at 1.0 (default: 0.1, minimum: 0.001).
    ///     files_limit: Maximum number of files the database keeps open
    ///         (default: 128).
    ///
    /// Returns:
    ///     ConsensusStorage: A new ConsensusStorage instance.
    ///
    /// Raises:
    ///     ConsensusStorageOpenError: If the database cannot be opened.
    ///     ConsensusStorageVersionMismatchError: If the database version is
    ///         not the one supported by this SDK release.
    ///     ConsensusStorageNotInitializedError: If the data directory holds
    ///         no initialized consensus.
    #[new]
    #[pyo3(signature = (datadir, network_id, ram_scale=None, files_limit=None))]
    pub fn ctor(
        py: Python<'_>,
        datadir: PathBuf,
        #[gen_stub(override_type(type_repr = "NetworkId | str"))] network_id: PyNetworkId,
        ram_scale: Option<f64>,
        files_limit: Option<i32>,
    ) -> PyResult<Self> {
        Self::open(
            py,
            Source::DataDir(datadir),
            network_id,
            ram_scale,
            files_limit,
        )
    }

    /// Open a consensus database directory directly.
    ///
    /// Skips the lookup of the active consensus (and the database version
    /// check) done through the meta database. Useful for a copy or
    /// checkpoint of a consensus database.
    ///
    /// Args:
    ///     consensus_db_dir: The consensus database directory (e.g.
    ///         `<datadir>/consensus/consensus-001`).
    ///     network_id: The network the node runs on.
    ///     ram_scale: Scale applied to the store cache budgets, which add up
    ///         to roughly 1GB at 1.0 (default: 0.1, minimum: 0.001).
    ///     files_limit: Maximum number of files the database keeps open
    ///         (default: 128).
    ///
    /// Returns:
    ///     ConsensusStorage: A new ConsensusStorage instance.
    ///
    /// Raises:
    ///     ConsensusStorageOpenError: If the database cannot be opened.
    ///     ConsensusStorageNotInitializedError: If the directory is not an
    ///         initialized consensus database.
    #[staticmethod]
    #[pyo3(signature = (consensus_db_dir, network_id, ram_scale=None, files_limit=None))]
    pub fn from_consensus_db_dir(
        py: Python<'_>,
        consensus_db_dir: PathBuf,
        #[gen_stub(override_type(type_repr = "NetworkId | str"))] network_id: PyNetworkId,
        ram_scale: Option<f64>,
        files_limit: Option<i32>,
    ) -> PyResult<Self> {
        Self::open(
            py,
            Source::ConsensusDbDir(consensus_db_dir),
            network_id,
            ram_scale,
            files_limit,
        )
    }

    /// Reopen the database to see data written since it was opened.
    ///
    /// Stores previously obtained from this instance read from the reopened
    /// database. When opened from a data directory, the active consensus is
    /// resolved again. Safe to call while other threads are reading. If
    /// reopening fails, the current connection is kept.
    ///
    /// Raises:
    ///     ConsensusStorageOpenError: If the database cannot be opened.
    ///     ConsensusStorageVersionMismatchError: If the database version is
    ///         not the one supported by this SDK release.
    ///     ConsensusStorageNotInitializedError: If no initialized consensus
    ///         is found.
    pub fn reopen(&self, py: Python<'_>) -> PyResult<()> {
        let (source, network_id) = (self.source.clone(), self.network_id);
        let (ram_scale, files_limit) = (self.ram_scale, self.files_limit);
        let handle = self.handle.clone();

        let consensus_db_dir = py
            .detach(move || {
                let open = || open_storage(&source, network_id, ram_scale, files_limit);

                // Open the new connection before releasing the current one,
                // so that readers in other threads never see a closed
                // storage. Release it first only when the file descriptor
                // budget has no room for both
                let (dir, storage) = match open() {
                    Err(NativeError::OpenFdBudget(_)) if handle.get().is_some() => {
                        drop(handle.replace(None));
                        open()
                    }
                    result => result,
                }?;
                drop(handle.replace(Some(storage)));
                Ok::<_, NativeError>(dir)
            })
            .into_py_result()?;
        *self.consensus_db_dir.lock().unwrap() = consensus_db_dir;
        Ok(())
    }

    /// Close the database.
    ///
    /// Reads on this instance, and on stores obtained from it, raise
    /// `ConsensusStorageClosedError` afterwards. Closing twice is a no-op.
    pub fn close(&self, py: Python<'_>) {
        let handle = self.handle.clone();
        py.detach(move || drop(handle.replace(None)));
    }

    /// Whether the database has been closed.
    #[getter]
    pub fn get_is_closed(&self) -> bool {
        self.handle.get().is_none()
    }

    /// The consensus database directory that is open (or was last open).
    #[getter]
    pub fn get_consensus_db_dir(&self) -> PathBuf {
        self.consensus_db_dir.lock().unwrap().clone()
    }

    /// The network of the database.
    #[getter]
    pub fn get_network_id(&self) -> PyNetworkId {
        self.network_id.into()
    }

    pub fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (_exc_type=None, _exc_value=None, _traceback=None))]
    pub fn __exit__(
        &self,
        py: Python<'_>,
        _exc_type: Option<Bound<'_, PyAny>>,
        _exc_value: Option<Bound<'_, PyAny>>,
        _traceback: Option<Bound<'_, PyAny>>,
    ) {
        self.close(py);
    }

    /// Block statuses.
    #[getter]
    pub fn get_statuses_store(&self) -> PyDbStatusesStore {
        PyDbStatusesStore(self.handle.clone())
    }

    /// Level 0 block relations (parents and children).
    #[getter]
    pub fn get_relations_store(&self) -> PyDbRelationsStore {
        PyDbRelationsStore(self.handle.clone())
    }

    /// The pruning point and retention roots.
    #[getter]
    pub fn get_pruning_point_store(&self) -> PyDbPruningStore {
        PyDbPruningStore(self.handle.clone())
    }

    /// The selected tip among headers.
    #[getter]
    pub fn get_headers_selected_tip_store(&self) -> PyDbHeadersSelectedTipStore {
        PyDbHeadersSelectedTipStore(self.handle.clone())
    }

    /// The tips of the block DAG among blocks with a body.
    #[getter]
    pub fn get_body_tips_store(&self) -> PyDbTipsStore {
        PyDbTipsStore(self.handle.clone())
    }

    /// The pruning point UTXO set and its metadata.
    #[getter]
    pub fn get_pruning_meta_stores(&self) -> PyPruningMetaStores {
        PyPruningMetaStores(self.handle.clone())
    }

    /// The virtual state and virtual UTXO set.
    #[getter]
    pub fn get_virtual_stores(&self) -> PyVirtualStores {
        PyVirtualStores(self.handle.clone())
    }

    /// The selected (virtual) chain, indexed by position.
    #[getter]
    pub fn get_selected_chain_store(&self) -> PyDbSelectedChainStore {
        PyDbSelectedChainStore(self.handle.clone())
    }

    /// Level 0 GHOSTDAG data.
    #[getter]
    pub fn get_ghostdag_store(&self) -> PyDbGhostdagStore {
        PyDbGhostdagStore(self.handle.clone())
    }

    /// Block headers.
    #[getter]
    pub fn get_headers_store(&self) -> PyDbHeadersStore {
        PyDbHeadersStore(self.handle.clone())
    }

    /// Block transactions (block bodies).
    #[getter]
    pub fn get_block_transactions_store(&self) -> PyDbBlockTransactionsStore {
        PyDbBlockTransactionsStore(self.handle.clone())
    }

    /// Past pruning points, by index.
    #[getter]
    pub fn get_past_pruning_points_store(&self) -> PyDbPastPruningPointsStore {
        PyDbPastPruningPointsStore(self.handle.clone())
    }

    /// Mergeset blocks excluded from the DAA window, per block.
    #[getter]
    pub fn get_daa_excluded_store(&self) -> PyDbDaaStore {
        PyDbDaaStore(self.handle.clone())
    }

    /// Merge depth roots and finality points, per block.
    #[getter]
    pub fn get_depth_store(&self) -> PyDbDepthStore {
        PyDbDepthStore(self.handle.clone())
    }

    /// Pruning samples, per block.
    #[getter]
    pub fn get_pruning_samples_store(&self) -> PyDbPruningSamplesStore {
        PyDbPruningSamplesStore(self.handle.clone())
    }

    /// UTXO diffs of chain blocks.
    #[getter]
    pub fn get_utxo_diffs_store(&self) -> PyDbUtxoDiffsStore {
        PyDbUtxoDiffsStore(self.handle.clone())
    }

    /// Acceptance data of chain blocks.
    #[getter]
    pub fn get_acceptance_data_store(&self) -> PyDbAcceptanceDataStore {
        PyDbAcceptanceDataStore(self.handle.clone())
    }
}
