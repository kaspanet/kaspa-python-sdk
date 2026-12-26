//! Read-only wrappers over the kaspad consensus stores.
//!
//! One module per rusty-kaspa store (`kaspa_consensus::model::stores`).
//! Each class exposes the store's reader API. Hashes are accepted as `Hash`
//! or hex `str` and returned as hex `str`.

pub mod acceptance_data;
pub mod block_transactions;
pub mod daa;
pub mod depth;
pub mod ghostdag;
pub mod headers;
pub mod headers_selected_tip;
pub mod past_pruning_points;
pub mod pruning;
pub mod pruning_meta;
pub mod pruning_samples;
pub mod relations;
pub mod selected_chain;
pub mod statuses;
pub mod tips;
pub mod utxo_diffs;
pub mod utxo_set;
pub mod virtual_state;

pub use acceptance_data::PyDbAcceptanceDataStore;
pub use block_transactions::PyDbBlockTransactionsStore;
pub use daa::PyDbDaaStore;
pub use depth::PyDbDepthStore;
pub use ghostdag::PyDbGhostdagStore;
pub use headers::PyDbHeadersStore;
pub use headers_selected_tip::PyDbHeadersSelectedTipStore;
pub use past_pruning_points::PyDbPastPruningPointsStore;
pub use pruning::PyDbPruningStore;
pub use pruning_meta::PyPruningMetaStores;
pub use pruning_samples::PyDbPruningSamplesStore;
pub use relations::PyDbRelationsStore;
pub use selected_chain::PyDbSelectedChainStore;
pub use statuses::PyDbStatusesStore;
pub use tips::PyDbTipsStore;
pub use utxo_diffs::PyDbUtxoDiffsStore;
pub use utxo_set::PyDbUtxoSetStore;
pub use virtual_state::{PyDbVirtualStateStore, PyVirtualStores};
