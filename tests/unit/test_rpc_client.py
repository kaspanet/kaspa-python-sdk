"""
Unit tests for RpcClient request wiring that need no node and no event loop.

An RpcClient method parses and validates its request dict synchronously,
*before* handing the call off to the async runtime. So a malformed request
raises immediately -- without a connection or a running event loop -- whereas a
well-formed request would instead fail later with "no running event loop". These
tests assert the former and use the latter as the discriminator that proves
validation happens up front.
"""

import pytest

from kaspa import RpcClient

# An offline client: constructed but never connected.
URL = "ws://127.0.0.1:17110"


def _client():
    return RpcClient(url=URL, network_id="mainnet")


class TestRpcClientConstruction:
    def test_construct_offline(self):
        client = _client()
        assert isinstance(client, RpcClient)
        assert client.is_connected is False


class TestGetSeqCommitLaneProofWiring:
    """get_seq_commit_lane_proof is exposed and validates its request
    (blockHash + laneKey) synchronously, before any network/await."""

    def test_missing_required_field_rejected_synchronously(self):
        with pytest.raises(Exception, match="laneKey"):
            _client().get_seq_commit_lane_proof({"blockHash": "a" * 64})

    def test_malformed_block_hash_rejected_synchronously(self):
        with pytest.raises(Exception) as exc_info:
            _client().get_seq_commit_lane_proof(
                {"blockHash": "not-a-hash", "laneKey": "a" * 64}
            )
        # Rejected by hash parsing, not by the async runtime: confirms validation
        # runs before the await (no event loop required).
        assert "no running event loop" not in str(exc_info.value)


class TestGetUtxosByAddressesV2Wiring:
    """get_utxos_by_addresses_v2 is exposed and validates its request
    (addresses + optional bounds/cursor/limit) synchronously."""

    def test_missing_addresses_rejected_synchronously(self):
        with pytest.raises(Exception, match="addresses"):
            _client().get_utxos_by_addresses_v2({"limit": 10})

    def test_malformed_cursor_rejected_synchronously(self):
        with pytest.raises(Exception) as exc_info:
            _client().get_utxos_by_addresses_v2({
                "addresses": ["kaspa:qpamkvhgh0kzx50gwvvp5xs8ktmqutcy3dfs9dc3w7lm9rq0zs76vf959mmrp"],
                "cursor": {"startDaaScore": "not-a-number"},
            })
        assert "no running event loop" not in str(exc_info.value)


class TestGetUtxosByCovenantIdsWiring:
    """get_utxos_by_covenant_ids is exposed and validates its request
    (covenantIds + scriptPublicKeys) synchronously."""

    def test_missing_required_field_rejected_synchronously(self):
        with pytest.raises(Exception, match="scriptPublicKeys"):
            _client().get_utxos_by_covenant_ids({"covenantIds": ["a" * 64]})


# A `scriptPublicKey` dict whose `version` or `script` has the wrong type.
# rusty-kaspa before v2.3.0 panicked on these while deserializing the request,
# which reached Python as an uncatchable `pyo3_runtime.PanicException`.
MALFORMED_SCRIPT_PUBLIC_KEYS = [
    {"version": "0", "script": "51"},
    {"version": 0, "script": 51},
]


class TestMalformedScriptPublicKey:
    """A malformed scriptPublicKey in a request dict is an error, not a panic."""

    @pytest.mark.parametrize("script_public_key", MALFORMED_SCRIPT_PUBLIC_KEYS)
    def test_get_utxos_by_covenant_ids_rejected_synchronously(self, script_public_key):
        with pytest.raises(Exception) as exc_info:
            _client().get_utxos_by_covenant_ids(
                {"covenantIds": ["a" * 64], "scriptPublicKeys": [script_public_key]}
            )
        assert "no running event loop" not in str(exc_info.value)

    @pytest.mark.parametrize("script_public_key", MALFORMED_SCRIPT_PUBLIC_KEYS)
    def test_get_utxos_by_covenant_ids_cursor_rejected_synchronously(self, script_public_key):
        with pytest.raises(Exception) as exc_info:
            _client().get_utxos_by_covenant_ids({
                "covenantIds": ["a" * 64],
                "scriptPublicKeys": [],
                "cursor": {
                    "startCovenantId": "a" * 64,
                    "startDaaScore": 0,
                    "startScriptPublicKey": script_public_key,
                    "startOutpoint": {"transactionId": "a" * 64, "index": 0},
                },
            })
        assert "no running event loop" not in str(exc_info.value)

    @pytest.mark.parametrize("script_public_key", MALFORMED_SCRIPT_PUBLIC_KEYS)
    def test_submit_block_rejected_synchronously(self, script_public_key):
        with pytest.raises(Exception) as exc_info:
            _client().submit_block({
                "block": {
                    "header": {
                        "version": 1,
                        "parentsByLevel": [],
                        "hashMerkleRoot": "a" * 64,
                        "acceptedIdMerkleRoot": "a" * 64,
                        "utxoCommitment": "a" * 64,
                        "timestamp": 0,
                        "bits": 0,
                        "nonce": 0,
                        "daaScore": 0,
                        "blueWork": "00",
                        "blueScore": 0,
                        "pruningPoint": "a" * 64,
                    },
                    "transactions": [{
                        "version": 0,
                        "inputs": [],
                        "outputs": [{"value": 1, "scriptPublicKey": script_public_key}],
                        "lockTime": 0,
                        "subnetworkId": "00" * 20,
                        "gas": 0,
                        "payload": "",
                        "mass": 0,
                    }],
                },
                "allowNonDaaBlocks": False,
            })
        assert "no running event loop" not in str(exc_info.value)


class TestGetTransactionsByAcceptingBlockWiring:
    """get_transactions_by_accepting_block is exposed and validates its request
    (acceptingBlock selector + transactionIds) synchronously."""

    def test_missing_required_field_rejected_synchronously(self):
        with pytest.raises(Exception, match="transactionIds"):
            _client().get_transactions_by_accepting_block(
                {"acceptingBlock": {"daaScore": 1}}
            )

    def test_unknown_selector_rejected_synchronously(self):
        with pytest.raises(Exception) as exc_info:
            _client().get_transactions_by_accepting_block(
                {"acceptingBlock": {"blueScore": 1}, "transactionIds": ["a" * 64]}
            )
        assert "no running event loop" not in str(exc_info.value)
