"""
Read the most recent chain blocks directly from a node's consensus database.

Requires the data directory of a rusty-kaspa node (kaspad) on this machine. The
database is opened read-only, so the node may be running.

Usage:
    python examples/consensus_storage/chain_blocks.py <datadir> [network_id] [count]

e.g.
    python examples/consensus_storage/chain_blocks.py ~/.rusty-kaspa/kaspa-testnet-10/datadir testnet-10
"""

import sys
from pathlib import Path

from kaspa import ConsensusStorage


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)

    datadir = Path(sys.argv[1]).expanduser()
    network_id = sys.argv[2] if len(sys.argv) > 2 else "mainnet"
    count = int(sys.argv[3]) if len(sys.argv) > 3 else 10

    # The context manager closes the database on exit
    with ConsensusStorage(datadir, network_id) as storage:
        print(f"Opened {storage.consensus_db_dir}")
        print(f"Pruning point: {storage.pruning_point_store.pruning_point()}")

        ###
        # Walk the selected chain down from its tip
        ###
        tip_index, tip_hash = storage.selected_chain_store.get_tip()
        print(f"Chain tip: {tip_hash} (index {tip_index})")

        for index in range(tip_index, max(tip_index - count, -1), -1):
            chain_block_hash = storage.selected_chain_store.get_by_index(index)
            header = storage.headers_store.get_header(chain_block_hash)

            ###
            # Acceptance data lists, per merged block, the transactions this
            # chain block accepted
            ###
            acceptance_data = storage.acceptance_data_store.get(chain_block_hash)
            accepted_count = sum(len(merged["acceptedTransactions"]) for merged in acceptance_data)

            ###
            # The UTXO diff holds the UTXOs this chain block created and spent
            ###
            utxo_diff = storage.utxo_diffs_store.get(chain_block_hash)

            print(
                f"{chain_block_hash} daa_score={header['daaScore']} "
                f"merged_blocks={len(acceptance_data)} accepted_txs={accepted_count} "
                f"utxos_added={len(utxo_diff['add'])} utxos_removed={len(utxo_diff['remove'])}"
            )

            ###
            # Resolve the accepted transactions of each merged block
            ###
            for merged in acceptance_data:
                transactions = storage.block_transactions_store.get(merged["blockHash"])
                for accepted in merged["acceptedTransactions"]:
                    tx = transactions[accepted["indexWithinBlock"]]
                    value = sum(output["value"] for output in tx["outputs"])
                    print(f"  tx {tx['id']} outputs={len(tx['outputs'])} value={value}")


if __name__ == "__main__":
    main()
