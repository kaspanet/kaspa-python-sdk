---
search:
  boost: 0.2
---

## [Unreleased]

### Added
- `ConsensusStorage` opens the consensus database (RocksDB) of a local rusty-kaspa node in read-only mode and exposes the node's consensus stores (`headers_store`, `block_transactions_store`, `acceptance_data_store`, `utxo_diffs_store`, `selected_chain_store`, `ghostdag_store`, `virtual_stores`, and others) for direct reads. The database must have been written by a node whose database version matches the rusty-kaspa revision the SDK is built against.
- `ConsensusStorage` accepts `secondary_dir`, which opens the database as a RocksDB secondary instance. A secondary connection can stay open while the node runs, and `ConsensusStorage.catch_up()` makes the data the node has written since visible.
- `ConsensusStorage*Error` exceptions in `kaspa.exceptions`.
- Support for Python 3.15.
- `SilverScriptError.span` holds the `(start, end)` byte offsets of the offending source, or `None` when the error has no byte span. Syntax errors are always `None`: their location is in the message.

### Changed
- When an argument has the wrong type, the error no longer names the argument in its message. The name is now in an exception note (`while processing 'inputs'`), which tracebacks display. Python 3.10 has no exception notes, so the name is not shown there.
- Enum values returned by the SDK are now the same objects as the enum members, so `is` comparisons work (e.g. `network_id.network_type is NetworkType.Mainnet`).
- Type stubs now define `__all__`. It omits the RPC TypedDicts, which do not exist at runtime, so type checkers no longer see them through `from kaspa import *`. Import them by name instead.
- `SilverScriptError` messages no longer end with `(at bytes 0..0)` when the error is in code the compiler generated, which has no location in the source.

### Fixed
- The type stub for `RpcClient.add_event_listener()` and `RpcClient.remove_event_listener()` now declares `event` as `NotificationEvent | str`. It declared `NotificationEvent` only, so type checkers rejected event names such as `"block-added"`.
- Type stubs now declare every form accepted at runtime for network, address, hash, encoding, fee source, binary, payment output, and UTXO entry parameters (e.g. `NetworkId | str`, `str | bytes | list[int]`, `typing.Sequence[PaymentOutput | dict]`). They declared only the class, so type checkers rejected valid calls such as `RpcClient(network_id="mainnet")`.

### Development
*Internal SDK changes — not visible through the Python package API.*

- Building from source now compiles RocksDB (`librocksdb-sys`), which requires a C++ compiler and libclang.
- Bumped `pyo3` from 0.27 to 0.30.1, `pyo3-async-runtimes` from 0.27 to 0.30, `pyo3-log` to 0.13.5, and `pyo3-stub-gen` from 0.17.2 to 0.23.3.

## [2.3.0] - 2026-12-19

### Added
- `RpcClient.get_utxos_by_addresses_v2(request)` pages through UTXOs with an optional inclusive DAA-score range and a `nextCursor`. Requires a node started with `--utxoindex`.
- `RpcClient.get_utxos_by_covenant_ids(request)` pages through the UTXOs bound to covenant ids, with optional DAA-score bounds and script public key filters. Requires a node started with `--utxoindex --covenant-index`.
- `RpcClient.get_transactions_by_accepting_block(request)` returns full transactions with populated input UTXOs, selected by accepting block hash or DAA score.
- `create_transaction()` accepts `compute_budget` and `version`. Version 1 transactions commit a compute budget per input instead of a `sig_op_count`, and are required for covenant outputs. Version 0 (the default) now rejects covenant outputs, which are invalid on-chain without version 1.
- `WalletGeneratorPaymentOutputCovenantNotAllowedError` exception.

### Changed
- `Opcodes.OpZkPrecompile` is deprecated. rusty-kaspa deprecated the opcode over security concerns with the underlying proof systems: [BN254 / Groth16](https://blog.ethereum.org/2026/12/06/bn254-security-warning) and the native RISC Zero STARK verifier ([GHSA-g6qg-9j8p-7j87](https://github.com/risc0/risc0/security/advisories/GHSA-g6qg-9j8p-7j87)). The opcode keeps its value (`0xa6`), but avoid it in new scripts.
- `maximum_standard_transaction_mass()` is now 500,000 grams (was 100,000), matching rusty-kaspa's wallet-core.
- `calculate_transaction_mass()` returns the standard mass: the maximum of compute, normalized transient, and storage mass. Compute mass now includes each input's compute budget and an estimated signature script, so fees derived from it are no longer rejected with `RejectInsufficientComputeFee` on transactions with compute budgets.
- `update_transaction_mass()` writes the storage mass to `tx.mass` (it wrote the overall mass before). The standard-mass limit check is unchanged.
- `calculate_transaction_fee()` prices the relay (compute and transient) mass at the minimum relay fee rate; storage mass no longer increases the result.
- `Generator`, `create_transactions()`, and `estimate_transactions()` skip UTXOs bound to a covenant and reject covenant outputs with `WalletGeneratorPaymentOutputCovenantNotAllowedError`. Use `create_transaction(..., version=1, compute_budget=...)` for covenant transactions.
- `kaspa.experimental.silverscript.compile()` now rejects contracts that call the ZK builtins `g16.verify()`, `r0.g16.verify()`, and `r0.succinct.verify()` (or its `blake2b`, `poseidon2`, and `sha256` variants) with `SilverScriptError`. SilverScript removed its ZK support, following rusty-kaspa. Compiled contracts report compiler version `0.1.3` (was `0.1.0`).

### Breaking Changes
- The ZK script bindings are removed: `ZkScriptBuilder`, `FinalizedR0Script`, `R0SuccinctWitnessParts`, `prepare_r0_groth16_proof()`, `prepare_r0_succinct_witness()`, and the `ZkError` exception. rusty-kaspa removed its ZK SDK (see Changed). The `examples/zk` example and the ZK guide are removed with them.

### Fixed
- `RpcClient.get_utxos_by_covenant_ids()` and `RpcClient.submit_block()` no longer panic on a `scriptPublicKey` dict whose `version` or `script` has the wrong type. The panic surfaced as a `pyo3_runtime.PanicException`, which `except Exception` does not catch. Both now raise `RuntimeError`.
- The `RpcUtxoEntry` type stub now declares `scriptPublicKey` as a version-prefixed hex string, which is what RPC responses carry. It declared a `{version, script}` dict.

### Development
*Internal SDK changes — not visible through the Python package API.*

- Bumped the pinned `rusty-kaspa` dependency for the core `kaspa` module from `01b532e8` (v2.1.0) to `2607c462` (v2.3.0).
- Bumped the pinned `silverscript-lang`, `silverscript-abi`, and `debugger-session` dependencies from `3ed9733` (SilverScript v1.0.0) to `b510a7b` (SilverScript v1.0.3). `debugger-session` is now named `silverscript-debugger-session` upstream.
- `crates/silverscript` now takes `kaspa-consensus-core` and `kaspa-txscript` (both 2.3.0) from crates.io, matching SilverScript's own dependencies, instead of pinning a rusty-kaspa git revision.
- `crates/silverscript` is now its own Cargo workspace with its own `Cargo.lock`, so its rusty-kaspa dependencies (which follow SilverScript's) no longer share a lockfile with the core crate's.

## [2.1.0] - 2026-09-24

### Added
- **SilverScript compiler bindings** in the new `kaspa.experimental.silverscript` module. The module is experimental and its API may change between releases. See the [SilverScript guide](learn/silverscript/overview.md).
    - `compile()` compiles [SilverScript](https://github.com/kaspanet/silverscript) v1.0.0 contract source. It returns a `CompiledContract` with the locking script (`bytecode`), the ABI, the `state_span`, and the `template_hash`.
    - `build_sig_script()` and `build_sig_script_for_covenant_decl()` build the unlocking script for an entrypoint.
    - `artifact_json()` exports the portable ABI artifact. For the same source and constructor arguments it is byte-for-byte what the upstream `silverc` compiler writes.
    - `load_artifact()` reads that JSON back into a `ContractArtifact`, with no source and no compiler. `check_consistency()` verifies the artifact against its own bytecode, and `to_json()` serializes it again.
    - `entry(name)` looks up one entrypoint's `EntryAbi` (`name`, `params`, `dispatch_tag`). It raises `SilverScriptError` for a name the contract does not declare.
    - `debug_call()` runs an entrypoint through SilverScript's source-level debug engine, with no node needed. It returns a `DebugCallResult`, with a `FailureReport` when the call fails. With `trace=True` the result also carries a per-statement `TraceStep` trace. The `tx` argument describes the surrounding transaction, so covenant transitions can be debugged too.
    - `SilverScriptError` exception.
- **ZK script bindings** for locking a UTXO behind on-chain verification of a RISC Zero proof through the `OpZkPrecompile` opcode. Mirrors the WASM SDK.
    - `ZkScriptBuilder` with `new_r0()`, `commit_to_groth16()` / `commit_to_succinct()`, and `finalize_with_groth16_proof()` / `finalize_with_succinct_proof()`.
    - Fragment methods for composing scripts by hand: `add_data()`, `push_r0_groth16_proof()`, `push_r0_succinct_witness()`, `append_r0_groth16_verifier()`, `append_r0_succinct_verifier()`, their `*_with_fixed_journal` variants, and `append_r0_groth16_verifier_dynamic_image_id()`.
    - `FinalizedR0Script` (`sig_script`, `redeem_script`) and `R0SuccinctWitnessParts` (`claim`, `control_index`, `control_digests`, `seal`).
    - `prepare_r0_groth16_proof()` and `prepare_r0_succinct_witness()` convert a RISC Zero receipt into script pushes.
    - `ZkError` exception in `kaspa.exceptions`.
- `compute_sighash()` computes the signature hash for a transaction input.
- Two on-chain examples: `examples/silverscript/counter.py` runs a Counter covenant on testnet-10, and `examples/zk/groth16_onchain.py` does a Groth16 commit and redeem round trip.

### Changed
- The `covenants_enabled` argument of `ScriptBuilder()` and `ScriptBuilder.from_script()` is deprecated and ignored. The `ScriptBuilder.covenants_enabled` property is deprecated and always `True`. rusty-kaspa removed the flag now that Toccata is active on every network. Every builder now has the covenant opcodes, the explicit push opcodes, and the post-Toccata limits (1,000,000-byte scripts and elements, 1,000,000 ops), so a default `ScriptBuilder()` accepts pushes over 520 bytes. Using the argument or the property emits a `DeprecationWarning`. Both will be removed in a future major version. `ZkScriptBuilder.new_r0()` accepts the same deprecated argument.

### Fixed
- `Address(...)` and `Address.validate(...)` no longer panic on an address whose checksum is valid but whose payload has the wrong length for its version, or no payload at all. The panic surfaced as a `pyo3_runtime.PanicException`, which `except Exception` does not catch. `Address(...)` now raises `Exception` and `validate` returns `False`.
- `SighashType.AllAnyOneCanPay` now maps to hashtype `0x81` (`All | AnyOneCanPay`). It mapped to the bare `AnyOneCanPay` bit (`0x80`), which is not a valid hashtype, so signatures made with it were rejected by the script engine. `NoneAnyOneCanPay` and `SingleAnyOneCanPay` were already correct.
- `TransactionInput.to_dict()` now includes `computeBudget`, also when nested under `Transaction.to_dict()`. `from_dict` already accepted the key, but serialization dropped it, so a round trip through JSON reset the budget to 0.
- `UtxoEntry.to_dict()` and `UtxoEntryReference.to_dict()` now emit `covenantId` as a hex string instead of a `Hash` object, so dicts with covenant UTXOs are JSON-serializable. `from_dict` accepts either form.
- The type stubs no longer declare `UtxoEntries` twice. The duplicate could hide every method except `__repr__` from type checkers. The parameters behind it (`utxo_entry_source` on `create_transaction`; `entries` and `priority_entries` on `Generator`, `create_transactions`, and `estimate_transactions`) are now annotated `typing.Sequence[UtxoEntryReference]`, which is what they accept.
- The `requires-python` upper bound is now `<3.15` instead of `<=3.14`, which excluded every 3.14 patch release.

### Development
*Internal SDK changes — not visible through the Python package API.*

- The crate is now a Cargo workspace with three members: the core `kaspa` crate, `crates/silverscript` (a second `cdylib` with its own rusty-kaspa dependency graph), and `crates/core` (shared macros). The SilverScript module is injected into the wheel under `kaspa/experimental/silverscript/`.
- Bumped the pinned `rusty-kaspa` dependency for the core `kaspa` module from `cfafeb4c0` (v2.0.1) to `01b532e8` (v2.1.0).
- Pinned `silverscript-lang`, `silverscript-abi`, and `debugger-session` at `3ed9733` (SilverScript v1.0.0).

## [2.0.1] - 2026-06-18

### Added
- Wallet `sync-state` events now include an SMT-sync phase payload (`{processed, total}`), emitted during pruning-point SMT import in IBD.
- `RpcClient.get_seq_commit_lane_proof(request)` — new RPC method added in rusty-kaspa 2.0.0.

### Changed
- `GenesisCovenantGroup` is now constructible via `GenesisCovenantGroup(authorizing_input, outputs)` (with `authorizing_input`/`outputs` properties and a `__repr__`), and accepted as either an instance or a `{"authorizingInput": ..., "outputs": [...]}` dict wherever `Transaction.populate_genesis_covenants` takes a group.
- `calculate_storage_mass` now clamps the mean of input amounts to a minimum of 1, matching rusty-kaspa v2.0.1's `calc_storage_mass`.
- Promoted from Beta to Production/Stable (PyPI `Development Status` classifier).

### Fixed
- `CovenantBinding` dicts now use the flat `{"authorizingInput": ..., "covenantId": ...}` shape on both `to_dict()` and `from_dict()`, matching the 2.0.0 docs. Previously those keys were nested inside and `inner` key (e.g. `{"inner": {...}}`).
- The `covenant` key is now optional when building a `PaymentOutput`/`TransactionOutput` from a dict, matching the docs and WASM SDK. Previously a missing key raised `KeyError`, so a plain `{"address": ..., "amount": ...}` output dict failed.
- The `covenant_id(outpoint, auth_outputs)` function now appears in the type stubs (`.pyi`). Previously it was importable and callable at runtime but absent from the stubs, so it had no type hints or autocomplete.

### Development
- Bumped the pinned `rusty-kaspa` dependency from `90dbf07` to `cfafeb4c0` (v2.0.1).

## [2.0.0] - 2026-06-06

### Highlights
- Bumped the pinned `rusty-kaspa` dependency from `d290179` to `90dbf07` (v2.0.0, Toccata hardfork).
- Added full rusty-kaspa wallet API via the new `Wallet` class — wallet files, accounts, sending, transaction history, and events.
- Covenant (KIP-17) support for the Toccata hardfork — `CovenantBinding`, covenant opcodes, and covenant-aware transactions, UTXOs, and RPC types.
- Review Breaking Changes below before upgrading.

### Added
- Class `Wallet` exposed to Python, providing the full rusty-kaspa wallet API: lifecycle (`start`, `stop`, `connect`, `disconnect`, `set_network_id`, `get_status`), wallet file operations (`wallet_enumerate`, `wallet_create`, `wallet_open`, `wallet_close`, `wallet_reload`, `wallet_rename`, `wallet_change_secret`, `wallet_export`, `wallet_import`), private key data (`prv_key_data_enumerate`, `prv_key_data_create`, `prv_key_data_remove`, `prv_key_data_get`), accounts (`accounts_enumerate`, `accounts_create_bip32`, `accounts_create_keypair`, `accounts_import_bip32`, `accounts_import_keypair`, `accounts_rename`, `accounts_discovery`, `accounts_ensure_default`, `accounts_activate`, `accounts_get`, `accounts_create_new_address`, `accounts_get_utxos`), spending (`accounts_estimate`, `accounts_send`, `accounts_transfer`, `accounts_commit_reveal`, `accounts_commit_reveal_manual`), transaction history (`transactions_data_get`, `transactions_replace_note`, `transactions_replace_metadata`), storage (`batch`, `flush`, `retain_context`, `address_book_enumerate`), fee rate (`fee_rate_estimate`, `fee_rate_poller_enable`, `fee_rate_poller_disable`), and event listeners (`add_event_listener`, `remove_event_listener`).
- Class `AccountDescriptor` exposed to Python. Contains account metadata including kind, ID, name, balance, and addresses, and account kind specific properties: `account_index`, `xpub_keys`, `ecdsa`, `receive_address_index`, and `change_address_index` (each `None` when the property is not applicable to the account kind).
- Class `AccountId` exposed to Python. Hex-encoded identifier for a wallet account.
- Class `PrvKeyDataId` exposed to Python. Hex-encoded identifier for a private key data entry. Constructible from a hex string and accepted interchangeably with `str` by `Wallet` methods.
- Class `WalletDescriptor` exposed to Python. Contains wallet metadata including title and filename.
- Class `PrvKeyDataInfo` exposed to Python. Holds private key data info including ID, name, and encryption status.
- Class `PaymentOutput` is now constructible via `PaymentOutput(address, amount)`, and accepted as either an instance or a `{"address": ..., "amount": ...}` dict wherever the bindings take a `PaymentOutput`.
- Class `Fees` exposed to Python. Specifies transaction fees as an absolute sompi amount with an optional fee source.
- Enum `WalletEventType` exposed to Python. Enumerates wallet event types such as connection, account, and transaction events.
- Enum `AccountsDiscoveryKind` exposed to Python. Specifies the account discovery method (e.g. Bip44).
- Enum `NewAddressKind` exposed to Python. Indicates whether a new address is for receiving or change.
- Enum `CommitRevealAddressKind` exposed to Python. Specifies the address type for commit-reveal operations.
- Enum `PrvKeyDataVariantKind` exposed to Python. Identifies the storage format of private key data (mnemonic, seed, etc.).
- Enum `TransactionKind` exposed to Python. Categorizes transactions by type (incoming, outgoing, change, etc.).
- Enum `FeeSource` exposed to Python. Indicates who pays the transaction fee: sender or receiver.
- Enum `AccountKind` exposed to Python. Represents the account type (legacy, bip32, multisig, keypair, etc.).
- Wallet-specific exception classes populated into the `kaspa.exceptions` submodule, covering the rusty-kaspa wallet error variants (e.g. `WalletInsufficientFundsError`, `WalletAccountNotFoundError`, `WalletNotSyncedError`, etc.).
- Examples under `examples/wallet/` demonstrating wallet usage
- TypedDicts for `RpcClient` subscription event payloads — `BlockAddedEvent`, `VirtualChainChangedEvent`, `FinalityConflictEvent`, `FinalityConflictResolvedEvent`, `UtxosChangedEvent`, `SinkBlueScoreChangedEvent`, `VirtualDaaScoreChangedEvent`, `PruningPointUtxoSetOverrideEvent`, `NewBlockTemplateEvent`, `ConnectEvent`, `DisconnectEvent` — and their notification body TypedDicts (`RpcBlockAddedNotification`, etc.) for typing event-listener callbacks.
- `RpcClient.get_block_reward_info(request)` — new RPC returning a block's reward info (header, block color, confirmation count, merging chain block hash, reward amount).
- `ScriptBuilder` covenant/engine flags: optional `covenants_enabled` and `sigop_script_units` arguments on `ScriptBuilder(...)` and `ScriptBuilder.from_script(...)`, plus read-only `covenants_enabled` / `sigop_script_units` properties (mirrors the WASM SDK's `ScriptBuilderOptions`).
- `Transaction.storage_mass` property and a `storageMass` key in the `Transaction` dict output (alongside the existing `mass`), mirroring the WASM SDK.
- Class `CovenantBinding` exposed to Python. Binds a transaction output to the covenant and the input authorizing its creation. Accepted as either an instance or a `{"authorizingInput": ..., "covenantId": ...}` dict wherever the bindings take a `CovenantBinding`.
- Class `GenesisCovenantGroup` exposed to Python. Describes a group of transaction outputs bound to a single covenant id, used with `Transaction.populate_genesis_covenants`.
- `Transaction.populate_genesis_covenants(groups)` — computes covenant ids and sets the bindings on the targeted outputs.
- Function `covenant_id(outpoint, auth_outputs)` exposed to Python. Computes a covenant id from the authorizing input outpoint and ordered auth outputs.
- `PaymentOutput.with_covenant(address, amount, covenant)` static method, plus an optional `covenant` key in `PaymentOutput` dicts.
- `TransactionOutput`: optional `covenant_id` constructor argument, and a `covenant` key in `to_dict()` / `from_dict()`.
- `TransactionInput`: `compute_budget` constructor argument (default 0) and read/write property; `from_dict()` accepts an optional `computeBudget` key.
- `UtxoEntry` / `UtxoEntryReference`: `covenantId` key in `to_dict()` / `from_dict()`.
- `Opcodes`: covenant and transaction-introspection opcodes (`OpTxVersion` through `OpTxInputScriptSigLen`, `OpAuthOutputCount`, `OpAuthOutputIdx`, `OpNum2Bin`, `OpBin2Num`, `OpInputCovenantId`, `OpCovInputCount`, `OpCovInputIdx`, `OpCovOutputCount`, `OpCovOutputIdx`, `OpChainblockSeqCommit`, `OpOutputCovenantId`, `OpCheckSigFromStack`, `OpCheckSigFromStackECDSA`, `OpBlake3`, `OpBlake3WithKey`, `OpZkPrecompile`, `OpBlake2bWithKey`), replacing the corresponding `OpUnknownXXX` placeholders.
- RPC TypedDicts: `RpcCovenantBinding`, plus `covenantId` on `RpcUtxoEntry`, `computeBudget` on `RpcTransactionInput`, and `covenant` on `RpcTransactionOutput`.
- Examples under `examples/covenants/` demonstrating KIP-17 covenant usage.
- `py.typed` marker (PEP 561) so type checkers use the bundled stubs.

### Changed
- The transaction mass field is now tracked as `storage_mass` following the Toccata hardfork; the Python-facing `mass` property, constructor argument, and dict key are retained as aliases.
- The network minimum relay fee was raised upstream to 100 sompi/gram (Toccata). Fees produced by the wallet and `Generator` reflect the new floor; explicit `fee_rate` values must meet it.
- `Hash` accepts `str` in addition to `Hash` instances wherever it is used as an argument, and gained a `to_hex()` method.
- `Address` accepts `str` in addition to `Address` instances wherever it is used as an argument.
- Added `__repr__` methods to: `Hash`, `Balance`, `Binary`, `Address`, `NetworkId`, `ScriptPublicKey`, `TransactionOutpoint`, `Transaction`, `TransactionInput`, `TransactionOutput`, `UtxoEntry`, `UtxoEntries` (consensus and generator helper), `UtxoEntryReference`, `ScriptBuilder`, `Wallet`, `Fees`, `PaymentOutput`, `Outputs`, `Generator`, `GeneratorSummary`, `PendingTransaction`, `BalanceStrings`, `UtxoProcessorEvent`, `UtxoProcessor`, `UtxoContext`, `Notification`, `Resolver`, `NotificationEvent`, `RpcClient`, `DerivationPath`, `XPub`, `PublicKey`, `XOnlyPublicKey`, `PublicKeyGenerator`.
- Documentation site reorganization & search ranking.
- Doc comments added or cleaned up across all Python-exposed classes, methods, and functions.
- Linux wheels now target `manylinux_2_28` (glibc 2.28+) instead of `manylinux2014` (glibc 2.17+). This was required because `openssl-sys` (pulled in transitively via `native-tls`/`tungstenite` for the wRPC `wss://` client) dropped support for the EOL OpenSSL 1.0.2 that the `manylinux2014` image ships; `manylinux_2_28` ships OpenSSL 1.1.1. Impact: binary wheels no longer install on EOL distros below glibc 2.28 (e.g. CentOS 7, Ubuntu 18.04).

### Breaking Changes
- Opcode `OpSubStr` renamed to `OpSubstr`. `OpUnknownXXX` placeholder names for opcodes `0xa6`-`0xa7`, `0xb2`-`0xc9`, `0xcb`-`0xd5`, and `0xd7`-`0xda` are replaced by their real opcode names (see Added).
- `TransactionInput(...)` gained a `compute_budget` parameter before `utxo`; positional callers passing `utxo` must update.
- `UtxoEntry.from_dict()` / `UtxoEntryReference.from_dict()` now require a `covenantId` key (value may be `None`).
- The network minimum relay fee was raised upstream to 100 sompi/gram (Toccata); explicit `fee_rate` values below the new floor are rejected.

### Development
*Internal SDK changes — not visible through the Python package API.*

- Bumped the pinned `rusty-kaspa` dependency from `d290179` to `90dbf07` (v2.0.0, Toccata hardfork).
- `py_error_map!` macro generating the wallet exception classes, the rusty-kaspa error → Python exception mapping, and `register_exceptions`. The mapping's `match` is exhaustive, so an upstream error variant addition fails the build until it is mapped.
- `IntoPyResult` trait for more ergonomic conversion of rusty-kaspa native errors into `PyResult`.
- `pyproject.toml`: set `python-source = "python"` and moved the package stub tree under `python/kaspa/` (`kaspa.pyi` → `python/kaspa/__init__.pyi`).
- Stub generation also emits `python/kaspa/exceptions/__init__.pyi`, making `kaspa.exceptions` a proper typed subpackage (`Py` prefix stripped from exception class names).
- `build-dev` script builds with `--strip` for smaller artifacts.
- Unit and integration test suites covering the `Wallet` API.
- Pytest options `--network-id` and `--rpc-url` for targeting integration tests at a specific network / node.
- Integration tests now default to `mainnet` (overridable via `--network-id` / `--rpc-url`). Prior, `testnet-10` was hardcoded.

## [1.1.0] - 2026-03-04

### Added
- Enum `PyAddressVersion` exposed to Python as `AddressVersion`
- Enum `PyNetworkType` exposed to Python as `NetworkType`
- Enum `PyEncoding` exposed to Python as `Encoding`
- Enum `PyNotificationEvent` exposed to Python as `NotificationEvent`
- Documentation site using [MkDocs](https://www.mkdocs.org/), [Material for MkDocs](https://squidfunk.github.io/mkdocs-material/), and [mike](https://github.com/jimporter/mike).
- Automatic generation of (most of) the stub (.pyi) file using `pyo3-stub-gen` crate and a binary. RPC TypedDicts (Request/Response structures, RPC types) are manually maintained in `kaspa_rpc.pyi` still.
- Unit and integration tests with [pytest]https://docs.pytest.org/en/stable/.
- `GetVirtualChainFromBlockV2` RPC method.
- `to_dict()` method for `Transaction`, `TransactionInput`, `TransactionOutput`, `TransactionOutpoint`, `UtxoEntry`, `UtxoEntries`, and `UtxoEntryReference`.
- `from_dict()` method for `Transaction`, `TransactionInput`, `TransactionOutput`, `TransactionOutpoint`, and `UtxoEntry`.
- Classes `UtxoProcessor` and `UtxoContext` bindings for UTXO tracking and mature range access.
- Enum `PyUtxoProcessorEvent` exposed to Python as `UtxoProcessorEvent`.
- Submodule `exceptions` where custom exceptions will be located. Currently empty given no custom exceptions exist (yet).
- `version` getter for `ScriptPublicKey`.
- Added to `GeneratorSummary`: `to_dict()` method, properties `network_id`, `mass`, and `stages`.

### Changed
- Bumped rusty-kaspa dependency version to commit d290179.
- Moved Kaspa Python SDK out of Rusty-Kaspa (as a workspace member crate) to its own dedicated repository. The internals of this project have changed significantly as a result. However, all APIs exposed to Python remain unchanged. 
- All Python-exposed structs and enums are prefixed with `Py` (e.g. `PyAddress`) internally. The corresponding Python class name has not changed (prefix is dropped in Python).
- All Python-exposed functions are prefixed with `py_` (e.g. `py_sign_message`) internally. The corresponding Python function name has not changed (prefix is dropped in Python).
- All enum parameter types across all functions/methods can be passed as a string (for backwards compatibility) or enum variant. Prior, only a string was accepted. `Opcodes` is the exception to this.
- Standardize internal Rust method names for getters/setters to comply with pyo3 and pyo3-stub-gen. Prefix all with `get_` or `set_`. Remove unnecessary name overrides.
- All setters changed to use consistent `value` for parameter name.
- `PrivateKeyGenerator` constructor accepts `xprv` parameter as both a `str` or `XPrv` instance now.
- `PublicKeyGenerator.from_master_xprv()` accepts `xprv` parameter as both a `str` or `XPrv` instance now.
- `Generator`, `create_transactions`, and `estimate_transactions` now accept `UtxoContext` entries (network_id optional for context inputs).
- Python 3.9 is no longer supported. Minimum supported version is now 3.10.
- Fix ScriptBuilder `add_op`/`add_ops` functions. `add_op` incorrectly allowed mulitple ops to be passed. `add_ops` incorrectly allowed a single op to be passed.

### Fixed
- `kaspa.pyi`: add overloads for `UtxoProcessor.add_event_listener` / `remove_event_listener` (typing only).

### Breaking Changes
- Python 3.9 is no longer supported. Minimum supported version is now 3.10.
- `Generator`, `create_transactions`, and `estimate_transactions` reordered parameters to keep required arguments first (entries, change_address, network_id optional). Positional callers must update.

## [1.0.1.post2] - 2025-11-13
### Added
- Support for Python 3.14

### Changed
- Specify Python compatibility as >=3.9,<=3.14
- Upgraded crate pyo3 from 0.24.2 to 0.27.1.
- Upgraded crate pyo3-async-runtimes from 0.24 to 0.27.0
- Upgraded crate pyo3-log from 0.12.4 to 0.13.2
- Upgraded crate serde-pyobject from 0.6.2 to 0.8.0
- CI updates


## [1.0.1.post1] - 2025-09-27
### Added
- Added RPC method `submit_block`.
- RPC method `get_virtual_chain_from_block` support of `minConfirmationCount`.
- RPC method doc strings in .pyi with expected `request` dict structure (for calls that require a `request` dict).

### Changed
- RPC method `submit_transaction`'s `request` parameter now supports key `allowOrphan`. A deprecation warning will print when key `allow_orphan` is used. Support for `allow_orphan` will be removed in future version. This moves towards case consistency.
- KeyError is now raised when an expected key is not contained in a dictionary. Prior, a general Exception was raised.
