# Read-only rusty-kaspa RocksDB access from Python

## What I found

- Upstream already has it: `ConnBuilder::build_readonly()` (RocksDB `open_for_read_only`) is in the rev the SDK pins (`2607c462`), so no fork is needed to open the DB.
- `MultiConsensusManagementStore::new_readonly()` + `active_consensus_dir_name()` are public upstream, so resolving `datadir/meta` → `datadir/consensus/consensus-NNN` works as kaspalytics does it.
- `ConsensusStorage::new(db, config)` and all its store fields are public, and every store's reader trait (`get_header`, `get`, `get_by_index`, `get_tip`, ...) is public.
- So phase 1 needs **zero rusty-kaspa changes**. Your kaspalytics fork patches are only needed for iteration, the utxoindex and secondary mode (phase 2).
- The secondary-open PR upstream (#1094) was closed unmerged; `build_secondary` exists only in your fork.

## Phase 1: consensus stores, point reads (no upstream changes)

- Add `kaspa-consensus` and `kaspa-database` at the same pinned rev to the root `Cargo.toml` (same rev as core, so no second cdylib like SilverScript).
- New `src/db/` module with a `ConsensusStorage` pyclass wrapping `Arc<ConsensusStorage>`, mirroring the Rust struct: one property per store, each a small pyclass exposing only reader methods.
- Constructor: `ConsensusStorage.open(datadir, network_id, ram_scale=...)` resolves the active consensus dir via the meta DB; a second form takes an explicit consensus DB path.
- Build the config as kaspalytics does (`ConfigBuilder::new(params).adjust_perf_params_to_consensus_params()`), but default `ram_scale` low: the full-size caches budget about 1 GB.
- First stores: headers, block_transactions, acceptance_data, utxo_diffs, selected_chain, ghostdag, statuses, relations, pruning_point, past_pruning_points, body_tips, headers_selected_tip, virtual state, depth, daa_excluded.
- Return values: convert through the RPC model types (`RpcHeader`, `RpcTransaction`, ...) so dicts match what `RpcClient` already returns; hashes as hex strings.
- Release the GIL around every read; map `StoreError::KeyNotFound` to `KeyError`, the rest to a new `DbError` exception.
- Support `close()` and the context-manager protocol so the DB handle and file descriptors are released deterministically.

## Safety checks at open

- Refuse a missing path (already in `build_readonly`) and an empty or never-synced DB: `ConsensusStorage::new` runs `reachability::init` / `relations::init`, which write (and panic on a read-only DB) if the origin row is absent. Probe for it before constructing.
- Compare the meta DB `version()` with `LATEST_DB_VERSION` (7 at this pin) and raise a clear error on mismatch, since the SDK's pinned rev must match the node's schema.
- `ConnBuilder` takes its file limit from `kaspa_utils::fd_budget`; pick a modest default (macOS soft limit is 256), expose `files_limit`, and surface the budget error instead of unwrapping.

## Semantics to document

- A read-only handle is a snapshot as of open; it does not see later writes from a running kaspad. Provide `reopen()`.
- Against a live node, compaction and pruning can delete files under a long-lived handle and reads then fail. kaspalytics avoids this with checkpoints or a secondary; phase 1 documents it and recommends short-lived handles.

## Phase 2: needs rusty-kaspa visibility changes (upstream PR, port of your fork commits)

- utxoindex: `pub mod stores` plus public `Store` fields or reader methods, to wrap `kaspa_utxoindex` `Store` (UTXOs by script public key and covenant id, circulating supply, tips).
- Iteration: public iterators on the consensus stores (their `access` fields are private) and `pub U64Key`; expose in Python as paged/cursor iteration, not a borrowed RocksDB iterator.
- Secondary mode: `build_secondary` + `try_catch_up_with_primary` for following a live node; reopen the discussion from #1094.
- Until merged, phase 2 can be developed against your fork rev, but released SDK builds should stay on a kaspanet rev.

## Build, CI and packaging

- First step is a spike: add the deps, build, and measure wheel size and CI time. `librocksdb-sys` is a long C++ build and bindgen needs libclang.
- Add clang/LLVM to the manylinux `before-script-linux`, the Windows job and the lint job; check the x86_64-apple-darwin cross build.
- If size or build time is unacceptable, fall back to a separate cdylib (`kaspa.experimental.db`) built and injected like SilverScript.

## Tests, docs, changelog

- Rust helper that builds a small simnet DB with `TestConsensus` into a temp dir; pytest opens it read-only and checks each store, `KeyError`, version mismatch and empty-DB errors.
- Opt-in test against a real datadir via an env var (e.g. `KASPA_DATADIR`), skipped otherwise.
- Regenerate stubs (`cargo run --bin stub-gen`), add a docs page and an example script reading a local testnet-10 datadir.
- `docs/CHANGELOG.md` under `[Unreleased]` → `Added`.

## Decisions for you

- Same cdylib (recommended) or separate experimental module from the start?
- Dict returns matching RPC shapes (recommended) or new typed classes such as `Header`?
- Ship phase 1 alone first, or wait for the upstream visibility PR so utxoindex and iteration land together?
