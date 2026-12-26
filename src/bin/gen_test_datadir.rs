//! Generates the kaspad data directories used by `tests/unit/test_consensus_storage.py`.
//!
//! Usage: `cargo run --bin gen-test-datadir -- <out_dir>`
//!
//! Writes into `<out_dir>`:
//!   * `valid/` - a simnet data directory (meta + consensus databases) holding
//!     a small DAG.
//!   * `version-mismatch/` - a data directory whose meta database reports an
//!     older database version.
//!   * `uninitialized/` - a data directory whose meta database has no active
//!     consensus.
//!   * `empty-db/` - an empty RocksDB database.
//!   * `manifest.json` - the block hashes of the DAG in `valid/`.
//!
//! The output is committed as `tests/fixtures/consensus_datadirs.tar.gz`. It
//! must be regenerated when a rusty-kaspa bump changes the database version:
//!
//! ```sh
//! cargo run --bin gen-test-datadir -- target/consensus_datadirs
//! tar -czf tests/fixtures/consensus_datadirs.tar.gz -C target/consensus_datadirs .
//! ```

use kaspa_consensus::{
    consensus::{
        factory::{ConsensusEntry, LATEST_DB_VERSION, MultiConsensusManagementStore},
        test_consensus::TestConsensus,
    },
    model::stores::DB,
    params::SIMNET_PARAMS,
};
use kaspa_consensus_core::config::ConfigBuilder;
use kaspa_database::prelude::ConnBuilder;
use kaspa_hashes::Hash;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

const META_DB: &str = "meta";
const CONSENSUS_DB: &str = "consensus";

fn create_db(path: PathBuf) -> Arc<DB> {
    fs::create_dir_all(&path).unwrap();
    ConnBuilder::default()
        .with_db_path(path)
        .with_files_limit(10)
        .build()
        .unwrap()
}

/// Creates the meta database of `datadir`.
fn create_meta_store(datadir: &Path) -> MultiConsensusManagementStore {
    MultiConsensusManagementStore::new(create_db(datadir.join(META_DB)))
}

/// Creates a data directory holding a small DAG and returns its manifest.
///
/// ```text
/// genesis <- 1 <- 2 <- 3 <- 4 <- 5 <- 7
///            ^                        |
///            +--- 6 <-----------------+
/// ```
fn generate_valid(datadir: &Path) -> serde_json::Value {
    let entry = ConsensusEntry::from_key(1);
    let mut meta_store = create_meta_store(datadir);
    meta_store.save_new_active_consensus(entry).unwrap();
    let dir_name = meta_store.active_consensus_dir_name().unwrap().unwrap();
    drop(meta_store);

    let config = ConfigBuilder::new(SIMNET_PARAMS)
        .skip_proof_of_work()
        .build();
    let db = create_db(datadir.join(CONSENSUS_DB).join(dir_name));
    let (notification_sender, _notification_receiver) = workflow_core::channel::unbounded();
    let consensus = TestConsensus::with_db(db, &config, notification_sender);
    let wait_handles = consensus.init();

    let genesis = config.genesis.hash;
    let block = |i: u64| Hash::from(i);
    let add_block = |hash: Hash, parents: Vec<Hash>| {
        futures::executor::block_on(consensus.add_utxo_valid_block_with_parents(
            hash,
            parents,
            vec![],
        ))
        .unwrap();
    };

    add_block(block(1), vec![genesis]);
    for i in 2..=5 {
        add_block(block(i), vec![block(i - 1)]);
    }
    add_block(block(6), vec![block(1)]);
    add_block(block(7), vec![block(5), block(6)]);

    consensus.shutdown(wait_handles);
    drop(consensus);

    let chain: Vec<String> = std::iter::once(genesis)
        .chain((1..=5).map(block))
        .chain(std::iter::once(block(7)))
        .map(|hash| hash.to_string())
        .collect();

    serde_json::json!({
        "genesis": genesis.to_string(),
        "chain": chain,
        "merged": block(6).to_string(),
        "dbVersion": LATEST_DB_VERSION,
    })
}

fn main() {
    let out_dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: gen-test-datadir <out_dir>"),
    );
    if out_dir.exists() {
        fs::remove_dir_all(&out_dir).unwrap();
    }

    let manifest = generate_valid(&out_dir.join("valid"));

    create_meta_store(&out_dir.join("version-mismatch"))
        .set_version(LATEST_DB_VERSION - 1)
        .unwrap();

    drop(create_meta_store(&out_dir.join("uninitialized")));

    drop(create_db(out_dir.join("empty-db")));

    fs::write(
        out_dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();

    println!("Generated test data directories in {}", out_dir.display());
}
