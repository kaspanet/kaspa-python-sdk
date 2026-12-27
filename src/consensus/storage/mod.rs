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
    config::{Config, ConfigBuilder, params::Params},
    network::{NetworkId, NetworkType},
};
use kaspa_database::{
    prelude::{CachePolicy, ConnBuilder, RocksDbPreset, StoreError, StoreResult},
    registry::DatabaseStorePrefixes,
};
use kaspa_utils::fd_budget;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};
use rocksdb::{DBWithThreadMode, MultiThreaded};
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

/// RocksDB memory budget of a secondary connection, as `ConnBuilder` sets
/// for a read-only one.
const SECONDARY_MEM_BUDGET: usize = 64 * 1024 * 1024;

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

/// Opens the RocksDB instance at `path` as a secondary instance, keeping
/// its own files in `secondary_dir`.
fn open_secondary_db(path: PathBuf, secondary_dir: &Path) -> Result<Arc<DB>, NativeError> {
    let open_error = |err: &dyn std::fmt::Display| {
        NativeError::Open(format!(
            "failed to open database at {} as secondary: {err}",
            path.display()
        ))
    };

    // RocksDB would report a missing database as a missing `CURRENT` file
    if !path.exists() {
        return Err(open_error(&"database path does not exist"));
    }
    std::fs::create_dir_all(secondary_dir).map_err(|err| {
        NativeError::Open(format!(
            "failed to create secondary directory {}: {err}",
            secondary_dir.display()
        ))
    })?;

    // `ConnBuilder` has no secondary mode, so build the options it builds
    let mut opts = rocksdb::Options::default();
    RocksDbPreset::Default.apply_to_options(&mut opts, 1, SECONDARY_MEM_BUDGET, None);
    // A secondary instance must keep every file of the database open, so
    // there is no limit to take from the file descriptor budget
    opts.set_max_open_files(-1);
    let guard = fd_budget::acquire_guard(0).map_err(|err| open_error(&err))?;

    let db =
        <DBWithThreadMode<MultiThreaded>>::open_as_secondary(&opts, path.as_path(), secondary_dir)
            .map_err(|err| {
                if err.as_ref().contains("Too many open files") {
                    open_error(&format!(
                        "{err}: a secondary connection keeps every file of the database \
                         open, raise the open files limit of the process"
                    ))
                } else {
                    open_error(&err)
                }
            })?;
    Ok(Arc::new(DB::new(db, guard)))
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

/// An open database and the consensus storage reading from it.
#[derive(Clone)]
struct Connection {
    db: Arc<DB>,
    config: Arc<Config>,
    storage: Arc<ConsensusStorage>,
    is_secondary: bool,
}

/// Opens the consensus storage described by `source`, as a secondary
/// instance when `secondary_dir` is given.
fn open_storage(
    source: &Source,
    network_id: NetworkId,
    ram_scale: f64,
    files_limit: i32,
    secondary_dir: Option<&Path>,
) -> Result<(PathBuf, Connection), NativeError> {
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

    let db = match secondary_dir {
        Some(secondary_dir) => open_secondary_db(consensus_db_dir.clone(), secondary_dir)?,
        None => open_readonly_db(consensus_db_dir.clone(), files_limit)?,
    };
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
    let config = Arc::new(config);
    let storage = ConsensusStorage::new(db.clone(), config.clone());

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

    let connection = Connection {
        db,
        config,
        storage,
        is_secondary: secondary_dir.is_some(),
    };
    Ok((consensus_db_dir, connection))
}

/// Shared handle to an open consensus storage.
///
/// Every store class holds a clone, so closing or reopening the owning
/// `ConsensusStorage` is seen by all stores obtained from it.
#[derive(Clone)]
pub struct StorageHandle {
    connection: Arc<RwLock<Option<Connection>>>,
    /// Held while catching up, as catch ups must not run concurrently.
    catch_up_lock: Arc<Mutex<()>>,
}

impl StorageHandle {
    fn new(connection: Connection) -> Self {
        Self {
            connection: Arc::new(RwLock::new(Some(connection))),
            catch_up_lock: Arc::new(Mutex::new(())),
        }
    }

    /// The open connection, if any.
    fn get(&self) -> Option<Connection> {
        self.connection.read().unwrap().clone()
    }

    /// Replaces the open connection, returning the previous one.
    fn replace(&self, connection: Option<Connection>) -> Option<Connection> {
        std::mem::replace(&mut *self.connection.write().unwrap(), connection)
    }

    /// Closes the open connection, then opens a new one with `open`.
    /// Readers in other threads wait instead of seeing a closed storage.
    fn replace_with<T>(
        &self,
        open: impl FnOnce() -> Result<(T, Connection), NativeError>,
    ) -> Result<T, NativeError> {
        let mut connection = self.connection.write().unwrap();
        drop(connection.take());
        let (value, new_connection) = open()?;
        *connection = Some(new_connection);
        Ok(value)
    }

    /// Catches a secondary connection up with the node.
    fn catch_up(&self) -> Result<(), NativeError> {
        let _guard = self.catch_up_lock.lock().unwrap();

        let connection = self.get().ok_or(NativeError::Closed)?;
        if !connection.is_secondary {
            return Err(NativeError::NotSecondary);
        }
        connection
            .db
            .try_catch_up_with_primary()
            .map_err(StoreError::from)?;

        // The stores cache what they read and only writes through them
        // update those caches, so stores built before the catch up keep
        // returning what they cached. Build new ones over the same database
        let storage = ConsensusStorage::new(connection.db.clone(), connection.config.clone());
        if let Some(current) = self.connection.write().unwrap().as_mut()
            && Arc::ptr_eq(&current.db, &connection.db)
        {
            current.storage = storage;
        }
        Ok(())
    }

    /// The open storage, or a `ConsensusStorageClosedError`.
    pub fn storage(&self) -> PyResult<Arc<ConsensusStorage>> {
        self.get()
            .map(|connection| connection.storage)
            .ok_or(NativeError::Closed)
            .into_py_result()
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
/// To follow a running node, pass `secondary_dir`. The database is then
/// opened as a RocksDB secondary instance, which keeps working while the
/// node compacts and prunes, and sees the data the node has written each
/// time `catch_up` is called.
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
    secondary_dir: Option<PathBuf>,
    consensus_db_dir: Mutex<PathBuf>,
}

impl PyConsensusStorage {
    fn open(
        py: Python<'_>,
        source: Source,
        network_id: PyNetworkId,
        ram_scale: Option<f64>,
        files_limit: Option<i32>,
        secondary_dir: Option<PathBuf>,
    ) -> PyResult<Self> {
        if secondary_dir.is_some() && files_limit.is_some() {
            return Err(NativeError::Open(
                "`files_limit` does not apply to a secondary connection".to_string(),
            ))
            .into_py_result();
        }

        let network_id = NetworkId::from(network_id);
        let ram_scale = ram_scale.unwrap_or(DEFAULT_RAM_SCALE);
        let files_limit = files_limit.unwrap_or(DEFAULT_FILES_LIMIT);

        let (consensus_db_dir, connection) = py
            .detach(|| {
                open_storage(
                    &source,
                    network_id,
                    ram_scale,
                    files_limit,
                    secondary_dir.as_deref(),
                )
            })
            .into_py_result()?;

        Ok(Self {
            handle: StorageHandle::new(connection),
            source,
            network_id,
            ram_scale,
            files_limit,
            secondary_dir,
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
    ///         (default: 128). Not accepted together with `secondary_dir`.
    ///     secondary_dir: Open the database as a secondary instance, which
    ///         can follow a running node with `catch_up`. A directory for
    ///         the files of the secondary instance, created if missing. It
    ///         must not be shared with another open connection.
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
    #[pyo3(signature = (datadir, network_id, ram_scale=None, files_limit=None, secondary_dir=None))]
    pub fn ctor(
        py: Python<'_>,
        datadir: PathBuf,
        #[gen_stub(override_type(type_repr = "NetworkId | str"))] network_id: PyNetworkId,
        ram_scale: Option<f64>,
        files_limit: Option<i32>,
        secondary_dir: Option<PathBuf>,
    ) -> PyResult<Self> {
        Self::open(
            py,
            Source::DataDir(datadir),
            network_id,
            ram_scale,
            files_limit,
            secondary_dir,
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
    ///         (default: 128). Not accepted together with `secondary_dir`.
    ///     secondary_dir: Open the database as a secondary instance, which
    ///         can follow a running node with `catch_up`. A directory for
    ///         the files of the secondary instance, created if missing. It
    ///         must not be shared with another open connection.
    ///
    /// Returns:
    ///     ConsensusStorage: A new ConsensusStorage instance.
    ///
    /// Raises:
    ///     ConsensusStorageOpenError: If the database cannot be opened.
    ///     ConsensusStorageNotInitializedError: If the directory is not an
    ///         initialized consensus database.
    #[staticmethod]
    #[pyo3(signature = (consensus_db_dir, network_id, ram_scale=None, files_limit=None, secondary_dir=None))]
    pub fn from_consensus_db_dir(
        py: Python<'_>,
        consensus_db_dir: PathBuf,
        #[gen_stub(override_type(type_repr = "NetworkId | str"))] network_id: PyNetworkId,
        ram_scale: Option<f64>,
        files_limit: Option<i32>,
        secondary_dir: Option<PathBuf>,
    ) -> PyResult<Self> {
        Self::open(
            py,
            Source::ConsensusDbDir(consensus_db_dir),
            network_id,
            ram_scale,
            files_limit,
            secondary_dir,
        )
    }

    /// Reopen the database to see data written since it was opened.
    ///
    /// Stores previously obtained from this instance read from the reopened
    /// database. When opened from a data directory, the active consensus is
    /// resolved again. Safe to call while other threads are reading. If
    /// reopening fails, the current connection is kept.
    ///
    /// A secondary connection is closed before it is opened again, as two
    /// connections cannot share its `secondary_dir`. It stays closed if
    /// reopening fails. Use `catch_up` to see data written by the node.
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
        let secondary_dir = self.secondary_dir.clone();
        let handle = self.handle.clone();

        let consensus_db_dir = py
            .detach(move || {
                let open = || {
                    open_storage(
                        &source,
                        network_id,
                        ram_scale,
                        files_limit,
                        secondary_dir.as_deref(),
                    )
                };
                if secondary_dir.is_some() {
                    return handle.replace_with(open);
                }

                // Open the new connection before releasing the current one,
                // so that readers in other threads never see a closed
                // storage. Release it first only when the file descriptor
                // budget has no room for both
                let (dir, connection) = match open() {
                    Err(NativeError::OpenFdBudget(_)) if handle.get().is_some() => {
                        drop(handle.replace(None));
                        open()
                    }
                    result => result,
                }?;
                drop(handle.replace(Some(connection)));
                Ok::<_, NativeError>(dir)
            })
            .into_py_result()?;
        *self.consensus_db_dir.lock().unwrap() = consensus_db_dir;
        Ok(())
    }

    /// Catch a secondary connection up with the node.
    ///
    /// Makes the data the node has written since the connection was opened,
    /// or since the last call, visible to this instance and to stores
    /// obtained from it. Safe to call while other threads are reading.
    ///
    /// Raises:
    ///     ConsensusStorageNotSecondaryError: If the storage was opened
    ///         without `secondary_dir`.
    ///     ConsensusStorageClosedError: If the storage has been closed.
    ///     ConsensusStorageStoreError: If catching up fails.
    pub fn catch_up(&self, py: Python<'_>) -> PyResult<()> {
        let handle = self.handle.clone();
        py.detach(move || handle.catch_up()).into_py_result()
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

    /// Whether the database is open as a secondary instance.
    #[getter]
    pub fn get_is_secondary(&self) -> bool {
        self.secondary_dir.is_some()
    }

    /// The directory of the secondary instance, if any.
    #[getter]
    pub fn get_secondary_dir(&self) -> Option<PathBuf> {
        self.secondary_dir.clone()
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
