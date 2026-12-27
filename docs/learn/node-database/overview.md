---
search:
  boost: 5
---

# Node Database

A rusty-kaspa node (kaspad) keeps its consensus state in a RocksDB database.
This SDK provides
[`ConsensusStorage`](../../reference/Classes/ConsensusStorage.md) for reading
that database directly from Python, on the machine the node's data directory
lives on. No RPC connection is involved.

[`ConsensusStorage`](../../reference/Classes/ConsensusStorage.md) is a binding
to rusty-kaspa's own `ConsensusStorage` struct, so reads go through the node's
store implementations. There are no key prefixes or serialization formats to
deal with in Python.

## An example

Open a node's data directory and read the tip of the selected chain:

```python
from kaspa import ConsensusStorage

datadir = "/home/user/.rusty-kaspa/kaspa-mainnet/datadir"

with ConsensusStorage(datadir, "mainnet") as storage:
    index, tip = storage.selected_chain_store.get_tip()
    header = storage.headers_store.get_header(tip)
    print(f"chain tip {tip} daaScore={header['daaScore']}")
```

## Opening a database

The constructor takes the node's data directory (the one holding the `meta`
and `consensus` directories) and the network the node runs on. It resolves
the active consensus database through the meta database, as the node does:

```python
storage = ConsensusStorage(datadir, "testnet-10")
print(storage.consensus_db_dir)  # .../datadir/consensus/consensus-003
```

To open a consensus database directory directly, such as a copy or a RocksDB
checkpoint, use
[`from_consensus_db_dir()`](../../reference/Classes/ConsensusStorage.md#kaspa.ConsensusStorage.from_consensus_db_dir):

```python
storage = ConsensusStorage.from_consensus_db_dir("/backups/consensus-003", "testnet-10")
```

Two optional arguments tune resource usage:

- `ram_scale` scales the store caches. The node's full-size caches add up
  to roughly 1GB; the default of `0.1` keeps a reader small. The minimum
  is `0.001`.
- `files_limit` is the maximum number of files the database keeps open
  (default `128`).

[`ConsensusStorage`](../../reference/Classes/ConsensusStorage.md) is a context
manager. Outside a `with` block, call
[`close()`](../../reference/Classes/ConsensusStorage.md#kaspa.ConsensusStorage.close)
to release the database.

## Read-only semantics

The database is opened in RocksDB read-only mode. Nothing is written to the
node's data directory, and the node may be running while it is read.

!!! warning "A connection is a snapshot"
    A read-only connection sees the database as it was when it was opened.
    Blocks the node processes afterwards are not visible until
    [`reopen()`](../../reference/Classes/ConsensusStorage.md#kaspa.ConsensusStorage.reopen)
    is called.

    While the node is running, compaction and pruning also delete files a
    connection still refers to. Reads that need such a file then raise
    `ConsensusStorageStoreError` ("No such file or directory"), and keep
    doing so until the connection is reopened. On a synced node this starts
    within a minute or two of opening. Against a running node, keep
    connections short-lived, or call `reopen()` every few seconds during a
    long job and retry a read that fails.

    `reopen()` takes a fraction of a second, may be called while other
    threads are reading, and keeps the current connection if it fails.

    To follow a running node for longer, open the database as a
    [secondary instance](#following-a-running-node) instead.

!!! info "Network"
    The database must belong to the network passed as `network_id`.
    Opening the database of another network raises
    `ConsensusStorageOpenError`.

!!! info "Database version"
    The store layouts are those of the rusty-kaspa revision this SDK release
    is built against. Opening the data directory of a node with a different
    database version raises `ConsensusStorageVersionMismatchError`.

## Following a running node

Pass `secondary_dir` to open the database as a RocksDB secondary instance.
A secondary connection keeps working while the node compacts and prunes, so
it can stay open for as long as the node runs. Call
[`catch_up()`](../../reference/Classes/ConsensusStorage.md#kaspa.ConsensusStorage.catch_up)
to see the data the node has written since the last call:

```python
import time

from kaspa import ConsensusStorage

with ConsensusStorage(datadir, "mainnet", secondary_dir="/tmp/kaspa-secondary") as storage:
    while True:
        storage.catch_up()
        index, tip = storage.selected_chain_store.get_tip()
        print(f"chain tip {tip} (index {index})")
        time.sleep(1)
```

`secondary_dir` is a directory of your own, created if missing, where the
secondary instance keeps its log files. Nothing is written to the node's
data directory. Do not share the directory between open connections.

Between two calls to `catch_up()` the connection is a snapshot, as a
read-only connection is. Reads made before and after a call may disagree:
the selected chain can reorganize near its tip, and pruning removes old
blocks. Call `catch_up()` between units of work, not in the middle of one.

!!! warning "Open files"
    A secondary connection keeps every file of the database open, which is
    several thousand files on a synced node, so `files_limit` does not
    apply. Opening fails with "Too many open files" under the common
    default limit of 1024. Raise the limit of the process first:

    ```python
    import resource

    _, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    resource.setrlimit(resource.RLIMIT_NOFILE, (hard, hard))
    ```

## Stores

Each attribute of
[`ConsensusStorage`](../../reference/Classes/ConsensusStorage.md) is one of
the node's consensus stores, named as in rusty-kaspa and exposing the store's
read methods:

| Attribute | Class | Holds |
| --- | --- | --- |
| `headers_store` | [`DbHeadersStore`](../../reference/Classes/DbHeadersStore.md) | Block headers |
| `block_transactions_store` | [`DbBlockTransactionsStore`](../../reference/Classes/DbBlockTransactionsStore.md) | Block bodies |
| `acceptance_data_store` | [`DbAcceptanceDataStore`](../../reference/Classes/DbAcceptanceDataStore.md) | Transactions accepted by each chain block |
| `utxo_diffs_store` | [`DbUtxoDiffsStore`](../../reference/Classes/DbUtxoDiffsStore.md) | UTXO diff of each chain block |
| `selected_chain_store` | [`DbSelectedChainStore`](../../reference/Classes/DbSelectedChainStore.md) | The selected chain, by index |
| `ghostdag_store` | [`DbGhostdagStore`](../../reference/Classes/DbGhostdagStore.md) | GHOSTDAG data |
| `statuses_store` | [`DbStatusesStore`](../../reference/Classes/DbStatusesStore.md) | Block statuses |
| `relations_store` | [`DbRelationsStore`](../../reference/Classes/DbRelationsStore.md) | Parents and children |
| `virtual_stores` | [`VirtualStores`](../../reference/Classes/VirtualStores.md) | Virtual state and the current UTXO set |
| `pruning_point_store` | [`DbPruningStore`](../../reference/Classes/DbPruningStore.md) | Pruning point and retention roots |
| `past_pruning_points_store` | [`DbPastPruningPointsStore`](../../reference/Classes/DbPastPruningPointsStore.md) | Past pruning points, by index |
| `pruning_meta_stores` | [`PruningMetaStores`](../../reference/Classes/PruningMetaStores.md) | The pruning point UTXO set |
| `pruning_samples_store` | [`DbPruningSamplesStore`](../../reference/Classes/DbPruningSamplesStore.md) | Pruning samples |
| `headers_selected_tip_store` | [`DbHeadersSelectedTipStore`](../../reference/Classes/DbHeadersSelectedTipStore.md) | Selected tip among headers |
| `body_tips_store` | [`DbTipsStore`](../../reference/Classes/DbTipsStore.md) | DAG tips |
| `depth_store` | [`DbDepthStore`](../../reference/Classes/DbDepthStore.md) | Merge depth roots and finality points |
| `daa_excluded_store` | [`DbDaaStore`](../../reference/Classes/DbDaaStore.md) | Mergeset blocks excluded from DAA windows |

A pruned node only holds block bodies, acceptance data and UTXO diffs above
its retention root
([`pruning_point_store.retention_period_root()`](../../reference/Classes/DbPruningStore.md#kaspa.DbPruningStore.retention_period_root)).

## Return values

Hashes are accepted as a hex `str` or a [`Hash`](../../reference/Classes/Hash.md),
and returned as hex strings.

Structured values are returned as dicts with camelCase keys. Headers,
transactions and UTXO entries have the same shape as in
[RPC](../rpc/overview.md) responses. Transactions carry no `verboseData`
(only a node populates it), so the transaction ID is provided under an `id`
key:

```python
for tx in storage.block_transactions_store.get(block_hash):
    print(tx["id"], len(tx["inputs"]), len(tx["outputs"]))
```

## Walking the selected chain

Chain blocks are indexed by position. Each chain block has acceptance data
(the transactions it accepted, per merged block) and a UTXO diff:

```python
tip_index, _ = storage.selected_chain_store.get_tip()

for index in range(tip_index, tip_index - 10, -1):
    chain_block = storage.selected_chain_store.get_by_index(index)

    for merged in storage.acceptance_data_store.get(chain_block):
        transactions = storage.block_transactions_store.get(merged["blockHash"])
        for accepted in merged["acceptedTransactions"]:
            tx = transactions[accepted["indexWithinBlock"]]
            print(chain_block, tx["id"])
```

## Reading the UTXO set

`virtual_stores.utxo_set` is the node's current UTXO set. Look up a single
outpoint with
[`get()`](../../reference/Classes/DbUtxoSetStore.md#kaspa.DbUtxoSetStore.get),
or page through the set with
[`seek_iterator()`](../../reference/Classes/DbUtxoSetStore.md#kaspa.DbUtxoSetStore.seek_iterator),
passing the last outpoint of each page as the cursor of the next:

```python
from kaspa import TransactionOutpoint

utxo_set = storage.virtual_stores.utxo_set
cursor = None

while True:
    page = utxo_set.seek_iterator(cursor, limit=10_000, skip_first=cursor is not None)
    if not page:
        break
    for pair in page:
        outpoint, entry = pair["outpoint"], pair["utxoEntry"]
        ...
    last = page[-1]["outpoint"]
    cursor = TransactionOutpoint(last["transactionId"], last["index"])
```

## Errors

Exceptions are in `kaspa.exceptions`:

| Exception | Raised when |
| --- | --- |
| `ConsensusStorageKeyNotFoundError` | A store has no entry for the requested key |
| `ConsensusStorageStoreError` | A database read fails |
| `ConsensusStorageOpenError` | The database cannot be opened |
| `ConsensusStorageVersionMismatchError` | The database version is not supported by this SDK release |
| `ConsensusStorageNotInitializedError` | The directory holds no initialized consensus |
| `ConsensusStorageClosedError` | The storage has been closed |
| `ConsensusStorageNotSecondaryError` | `catch_up()` is called on a storage opened without `secondary_dir` |

```python
from kaspa.exceptions import ConsensusStorageKeyNotFoundError

try:
    header = storage.headers_store.get_header(block_hash)
except ConsensusStorageKeyNotFoundError:
    header = None  # unknown or pruned block
```
