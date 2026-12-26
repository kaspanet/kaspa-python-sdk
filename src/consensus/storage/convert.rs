//! Converts kaspad consensus store values to Python dictionaries.
//!
//! Where an RPC model exists for a value (headers, transactions, UTXO
//! entries, outpoints), the dict is produced from that model so it has the
//! same shape `RpcClient` returns. The remaining store-only values follow
//! the same conventions: camelCase keys and hashes as hex strings.

use crate::traits::TryToPyDict;
use kaspa_consensus::{
    model::stores::{
        ghostdag::GhostdagData, headers::CompactHeaderData, virtual_state::VirtualState,
    },
    processes::ghostdag::ordering::SortableBlock,
};
use kaspa_consensus_core::{
    BlueWorkType, KType,
    acceptance_data::MergesetBlockAcceptanceData,
    header::Header,
    tx::{Transaction, TransactionOutpoint, UtxoEntry},
    utxo::{utxo_collection::UtxoCollection, utxo_diff::UtxoDiff},
};
use kaspa_hashes::Hash;
use kaspa_rpc_core::{RpcHeader, RpcTransaction, RpcTransactionOutpoint, RpcUtxoEntry};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use serde::Serialize;
use std::collections::HashMap;

/// Serializes `value` to a Python dict.
fn to_pydict<'py>(py: Python<'py>, value: &impl Serialize) -> PyResult<Bound<'py, PyDict>> {
    Ok(serde_pyobject::to_pyobject(py, value)?.cast_into::<PyDict>()?)
}

/// Converts hashes to their hex string representation.
pub fn hashes_to_strings<'a>(hashes: impl IntoIterator<Item = &'a Hash>) -> Vec<String> {
    hashes.into_iter().map(|hash| hash.to_string()).collect()
}

/// Converts a blue work value to the hex string used for `blueWork` in
/// RPC header dicts.
pub fn blue_work_to_py<'py>(
    py: Python<'py>,
    blue_work: &BlueWorkType,
) -> PyResult<Bound<'py, PyAny>> {
    Ok(serde_pyobject::to_pyobject(py, blue_work)?)
}

/// An outpoint together with its UTXO entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UtxoPair {
    outpoint: RpcTransactionOutpoint,
    utxo_entry: RpcUtxoEntry,
}

impl UtxoPair {
    pub fn new(outpoint: TransactionOutpoint, utxo_entry: UtxoEntry) -> Self {
        Self {
            outpoint: outpoint.into(),
            utxo_entry: utxo_entry.into(),
        }
    }
}

impl TryToPyDict for UtxoPair {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        to_pydict(py, self)
    }
}

fn utxo_collection_to_pairs(collection: &UtxoCollection) -> Vec<UtxoPair> {
    collection
        .iter()
        .map(|(outpoint, entry)| UtxoPair::new(*outpoint, entry.clone()))
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UtxoDiffDict {
    add: Vec<UtxoPair>,
    remove: Vec<UtxoPair>,
}

impl From<&UtxoDiff> for UtxoDiffDict {
    fn from(diff: &UtxoDiff) -> Self {
        Self {
            add: utxo_collection_to_pairs(&diff.add),
            remove: utxo_collection_to_pairs(&diff.remove),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GhostdagDataDict<'a> {
    blue_score: u64,
    blue_work: BlueWorkType,
    selected_parent: Hash,
    mergeset_blues: &'a [Hash],
    mergeset_reds: &'a [Hash],
    blues_anticone_sizes: HashMap<String, KType>,
}

impl<'a> From<&'a GhostdagData> for GhostdagDataDict<'a> {
    fn from(data: &'a GhostdagData) -> Self {
        Self {
            blue_score: data.blue_score,
            blue_work: data.blue_work,
            selected_parent: data.selected_parent,
            mergeset_blues: &data.mergeset_blues,
            mergeset_reds: &data.mergeset_reds,
            blues_anticone_sizes: data
                .blues_anticone_sizes
                .iter()
                .map(|(hash, size)| (hash.to_string(), *size))
                .collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BlockRewardDataDict {
    subsidy: u64,
    total_fees: u64,
    script_public_key: kaspa_consensus_core::tx::ScriptPublicKey,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VirtualStateDict<'a> {
    parents: &'a [Hash],
    ghostdag_data: GhostdagDataDict<'a>,
    daa_score: u64,
    bits: u32,
    past_median_time: u64,
    utxo_diff: UtxoDiffDict,
    seq_commit: Hash,
    mergeset_rewards: HashMap<String, BlockRewardDataDict>,
    mergeset_non_daa: Vec<Hash>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CompactHeaderDataDict {
    daa_score: u64,
    timestamp: u64,
    bits: u32,
    blue_score: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SortableBlockDict {
    hash: Hash,
    blue_work: BlueWorkType,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AcceptedTxEntryDict {
    transaction_id: Hash,
    index_within_block: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MergesetBlockAcceptanceDataDict {
    block_hash: Hash,
    accepted_transactions: Vec<AcceptedTxEntryDict>,
}

impl TryToPyDict for Header {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        to_pydict(py, &RpcHeader::from(self))
    }
}

impl TryToPyDict for Transaction {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = to_pydict(py, &RpcTransaction::from(self))?;

        // The RPC model carries the ID in `verboseData`, which only a node
        // populates. Set `id` as `Transaction.to_dict()` does.
        dict.set_item("id", self.id().to_string())?;

        Ok(dict)
    }
}

impl TryToPyDict for UtxoEntry {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        to_pydict(py, &RpcUtxoEntry::from(self.clone()))
    }
}

impl TryToPyDict for UtxoDiff {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        to_pydict(py, &UtxoDiffDict::from(self))
    }
}

impl TryToPyDict for GhostdagData {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        to_pydict(py, &GhostdagDataDict::from(self))
    }
}

impl TryToPyDict for VirtualState {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = VirtualStateDict {
            parents: &self.parents,
            ghostdag_data: GhostdagDataDict::from(&self.ghostdag_data),
            daa_score: self.daa_score,
            bits: self.bits,
            past_median_time: self.past_median_time,
            utxo_diff: UtxoDiffDict::from(&self.utxo_diff),
            seq_commit: self.seq_commit.0,
            mergeset_rewards: self
                .mergeset_rewards
                .iter()
                .map(|(hash, reward)| {
                    (
                        hash.to_string(),
                        BlockRewardDataDict {
                            subsidy: reward.subsidy,
                            total_fees: reward.total_fees,
                            script_public_key: reward.script_public_key.clone(),
                        },
                    )
                })
                .collect(),
            mergeset_non_daa: self.mergeset_non_daa.iter().copied().collect(),
        };
        to_pydict(py, &dict)
    }
}

impl TryToPyDict for CompactHeaderData {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = CompactHeaderDataDict {
            daa_score: self.daa_score,
            timestamp: self.timestamp,
            bits: self.bits,
            blue_score: self.blue_score,
        };
        to_pydict(py, &dict)
    }
}

impl TryToPyDict for SortableBlock {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = SortableBlockDict {
            hash: self.hash,
            blue_work: self.blue_work,
        };
        to_pydict(py, &dict)
    }
}

impl TryToPyDict for MergesetBlockAcceptanceData {
    fn try_to_pydict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = MergesetBlockAcceptanceDataDict {
            block_hash: self.block_hash,
            accepted_transactions: self
                .accepted_transactions
                .iter()
                .map(|entry| AcceptedTxEntryDict {
                    transaction_id: entry.transaction_id,
                    index_within_block: entry.index_within_block,
                })
                .collect(),
        };
        to_pydict(py, &dict)
    }
}
