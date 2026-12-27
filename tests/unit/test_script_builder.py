"""
Unit tests for ScriptBuilder and Opcodes classes.
"""

import warnings

import pytest

from kaspa import (
    ScriptBuilder,
    Opcodes,
    ScriptPublicKey,
    Address,
    pay_to_script_hash_script,
    pay_to_script_hash_signature_script,
    is_script_pay_to_pubkey,
    is_script_pay_to_pubkey_ecdsa,
    is_script_pay_to_script_hash,
)


class TestScriptBuilderCreation:
    """Tests for ScriptBuilder construction."""

    def test_create_empty_script_builder(self):
        """Test creating an empty ScriptBuilder."""
        builder = ScriptBuilder()
        assert isinstance(builder, ScriptBuilder)

    @pytest.mark.parametrize("script_input", ["51", bytes([0x51]), [0x51]])
    def test_create_script_builder_from_script(self, script_input):
        """Test creating a ScriptBuilder from various input types (hex, bytes, list)."""
        builder = ScriptBuilder.from_script(script_input)
        assert isinstance(builder, ScriptBuilder)


class TestScriptBuilderFlags:
    """sigop_script_units round-trips through both ScriptBuilder(...) and
    ScriptBuilder.from_script(...); covenants_enabled is a deprecated no-op."""

    # EngineFlags::default() sets sigop_script_units to Gram(1000), i.e.
    # 1000 * SCRIPT_UNITS_PER_GRAM (100) = 100_000. Pinned so an upstream change
    # to the default price is caught and audited rather than passing silently.
    DEFAULT_SIGOP_SCRIPT_UNITS = 100_000

    def test_defaults(self):
        for builder in (ScriptBuilder(), ScriptBuilder.from_script("51")):
            assert builder.sigop_script_units == self.DEFAULT_SIGOP_SCRIPT_UNITS

    def test_sigop_script_units_round_trip(self):
        for builder in (
            ScriptBuilder(sigop_script_units=250),
            ScriptBuilder.from_script("51", sigop_script_units=250),
        ):
            assert builder.sigop_script_units == 250

    def test_no_deprecation_warning_when_covenants_enabled_omitted(self):
        with warnings.catch_warnings():
            warnings.simplefilter("error", DeprecationWarning)
            ScriptBuilder()
            ScriptBuilder(sigop_script_units=250)
            ScriptBuilder.from_script("51")
            ScriptBuilder.from_script("51", sigop_script_units=250)

    @pytest.mark.parametrize("value", [True, False])
    def test_covenants_enabled_kwarg_is_deprecated_no_op(self, value):
        # Mirrors the WASM SDK's deprecated `covenantsEnabled` option: either
        # value is accepted but ignored, since rusty-kaspa removed the flag and
        # covenant opcodes / their script limits are always enabled.
        with pytest.warns(DeprecationWarning, match="covenants_enabled"):
            builder = ScriptBuilder(covenants_enabled=value)
        with pytest.warns(DeprecationWarning, match="covenants_enabled"):
            from_script = ScriptBuilder.from_script("51", covenants_enabled=value)
        # The post-Toccata limits apply regardless of the value passed: a
        # 521-byte push exceeded the pre-Toccata 520-byte element limit.
        builder.add_data(bytes(521))
        from_script.add_data(bytes(521))

    def test_covenants_enabled_property_is_deprecated_and_always_true(self):
        with pytest.warns(DeprecationWarning, match="covenants_enabled"):
            assert ScriptBuilder().covenants_enabled is True


class TestScriptBuilderLimits:
    """Script limits are the post-Toccata ones on every builder — there is no
    pre-Toccata mode any more."""

    def test_default_builder_accepts_pushes_over_520_bytes(self):
        # 520 bytes was the pre-Toccata element limit; the limit is now 1 MB.
        script = ScriptBuilder().add_data(bytes(521)).to_string()
        # OpPushData2 (0x4d) + little-endian 16-bit length 521 (0x0209) + data.
        assert script.startswith("4d0902")
        assert len(script) == (1 + 2 + 521) * 2

    def test_script_size_limit_is_one_megabyte(self):
        # A single push may not exceed the 1_000_000-byte script size.
        with pytest.raises(Exception):
            ScriptBuilder().add_data(bytes(1_000_001))


class TestScriptBuilderOperations:
    """Tests for ScriptBuilder operations."""

    @pytest.mark.parametrize("opcode", [Opcodes.OpTrue, 0x51])
    def test_add_op(self, opcode):
        """Test adding an opcode using Opcodes enum or integer."""
        builder = ScriptBuilder()
        result = builder.add_op(opcode)
        # Method should return self for chaining
        assert isinstance(result, ScriptBuilder)

    @pytest.mark.parametrize(
        "name, value",
        [
            ("OpSphincs", 0xDB),
            ("OpSigHash", 0xDC),
            ("OpWotsC", 0xDD),
            ("OpBlake2s", 0xE0),
            ("OpFieldAdd", 0xE1),
            ("OpFieldSub", 0xE2),
            ("OpFieldMul", 0xE3),
            ("OpMerkleFold", 0xE4),
            ("OpFieldDefine", 0xE5),
        ],
    )
    def test_add_post_quantum_op(self, name, value):
        """Test the Testnet 14 post-quantum and field opcodes and their byte values."""
        opcode = getattr(Opcodes, name)
        assert opcode.value == value
        assert ScriptBuilder().add_op(opcode).to_string() == f"{value:02x}"

    @pytest.mark.parametrize("opcodes", [[Opcodes.OpTrue, Opcodes.OpVerify], [0x51, 0x69]])
    def test_add_ops(self, opcodes):
        """Test adding multiple opcodes as enums or integers."""
        builder = ScriptBuilder()
        result = builder.add_ops(opcodes)
        assert isinstance(result, ScriptBuilder)

    @pytest.mark.parametrize("data", ["deadbeef", bytes([0xde, 0xad, 0xbe, 0xef]), [0xde, 0xad, 0xbe, 0xef]])
    def test_add_data(self, data):
        """Test adding data as hex string, bytes, or list of integers."""
        builder = ScriptBuilder()
        result = builder.add_data(data)
        assert isinstance(result, ScriptBuilder)

    def test_add_i64(self):
        """Test adding an i64 value."""
        builder = ScriptBuilder()
        result = builder.add_i64(12345)
        assert isinstance(result, ScriptBuilder)

    def test_add_lock_time(self):
        """Test adding a lock time."""
        builder = ScriptBuilder()
        result = builder.add_lock_time(1000000)
        assert isinstance(result, ScriptBuilder)

    def test_add_sequence(self):
        """Test adding a sequence number."""
        builder = ScriptBuilder()
        result = builder.add_sequence(0xFFFFFFFF)
        assert isinstance(result, ScriptBuilder)


class TestScriptBuilderChaining:
    """Tests for ScriptBuilder method chaining."""

    def test_chain_multiple_operations(self):
        """Test chaining multiple operations."""
        builder = ScriptBuilder()
        result = (
            builder
            .add_op(Opcodes.OpTrue)
            .add_op(Opcodes.OpVerify)
            .add_data("deadbeef")
        )
        assert result is not None

    def test_build_simple_script(self):
        """Test building a simple script."""
        builder = ScriptBuilder()
        builder.add_op(Opcodes.OpDup)
        builder.add_op(Opcodes.OpBlake2b)
        builder.add_op(Opcodes.OpEqualVerify)
        builder.add_op(Opcodes.OpCheckSig)

        script_str = builder.to_string()
        assert isinstance(script_str, str)
        assert len(script_str) > 0


class TestScriptBuilderOutput:
    """Tests for ScriptBuilder output methods."""

    def test_to_string(self):
        """Test converting script to string."""
        builder = ScriptBuilder()
        builder.add_op(Opcodes.OpTrue)

        script_str = builder.to_string()
        assert isinstance(script_str, str)

    def test_drain(self):
        """Test draining the script."""
        builder = ScriptBuilder()
        builder.add_op(Opcodes.OpTrue)

        script = builder.drain()
        assert isinstance(script, str)


class TestScriptBuilderP2SH:
    """Tests for ScriptBuilder P2SH (Pay-to-Script-Hash) functionality."""

    def test_create_pay_to_script_hash_script(self):
        """Test creating a P2SH script."""
        # Create a simple redeem script
        redeem_script_builder = ScriptBuilder()
        redeem_script_builder.add_op(Opcodes.OpTrue)

        p2sh_spk = redeem_script_builder.create_pay_to_script_hash_script()
        assert isinstance(p2sh_spk, ScriptPublicKey)

    def test_encode_pay_to_script_hash_signature_script(self):
        """Test encoding a P2SH signature script."""
        # Create a redeem script
        redeem_script_builder = ScriptBuilder()
        redeem_script_builder.add_op(Opcodes.OpTrue)

        # Encode signature script (with empty signature for testing)
        signature = "00"
        sig_script = redeem_script_builder.encode_pay_to_script_hash_signature_script(
            signature)
        assert isinstance(sig_script, str)


class TestCanonicalDataSize:
    """Tests for canonical data size calculation."""

    def test_canonical_data_size_small(self):
        """Test canonical data size for small data."""
        small_data = "ab"  # 1 byte
        size = ScriptBuilder.canonical_data_size(small_data)
        assert size >= 1

    def test_canonical_data_size_medium(self):
        """Test canonical data size for medium data."""
        medium_data = "ab" * 40  # 40 bytes
        size = ScriptBuilder.canonical_data_size(medium_data)
        assert size >= 40

    def test_canonical_data_size_bytes(self):
        """Test canonical data size with bytes input."""
        data = bytes([0x00] * 32)
        size = ScriptBuilder.canonical_data_size(data)
        assert size >= 32


class TestOpcodes:
    """Tests for Opcodes enum."""

    def test_opcode_values(self):
        """Test that opcode values are correct."""
        assert Opcodes.OpFalse.value == 0x00
        assert Opcodes.OpTrue.value == 0x51
        assert Opcodes.OpReturn.value == 0x6a
        assert Opcodes.OpDup.value == 0x76
        assert Opcodes.OpEqualVerify.value == 0x88
        assert Opcodes.OpCheckSig.value == 0xac

    def test_opcode_stack_operations(self):
        """Test stack operation opcodes."""
        assert Opcodes.OpDrop.value == 0x75
        assert Opcodes.OpDup.value == 0x76
        assert Opcodes.OpSwap.value == 0x7c

    def test_opcode_crypto_operations(self):
        """Test crypto operation opcodes."""
        assert Opcodes.OpSHA256.value == 0xa8
        assert Opcodes.OpBlake2b.value == 0xaa
        assert Opcodes.OpCheckSig.value == 0xac
        assert Opcodes.OpCheckSigVerify.value == 0xad
        assert Opcodes.OpCheckMultiSig.value == 0xae

    def test_opcode_numeric_operations(self):
        """Test numeric opcodes."""
        assert Opcodes.Op2.value == 0x52
        assert Opcodes.Op3.value == 0x53
        assert Opcodes.Op16.value == 0x60


class TestScriptHelperFunctions:
    """Tests for script helper functions."""

    def test_pay_to_script_hash_script_from_hex(self):
        """Test pay_to_script_hash_script with hex input."""
        redeem_script = "51"  # OP_TRUE
        result = pay_to_script_hash_script(redeem_script)
        assert isinstance(result, ScriptPublicKey)

    def test_pay_to_script_hash_signature_script(self):
        """Test pay_to_script_hash_signature_script."""
        redeem_script = "51"  # OP_TRUE
        signature = "00"
        result = pay_to_script_hash_signature_script(redeem_script, signature)
        assert isinstance(result, str)


class TestScriptTypeDetection:
    """Tests for script type detection functions."""

    def test_is_script_pay_to_pubkey(self, known_public_key):
        """Test detecting pay-to-pubkey scripts."""
        # Create a P2PK script
        address = known_public_key.to_address("mainnet")
        # For a proper P2PK test, we'd need the actual script
        # This is a basic test to ensure the function exists and runs
        result = is_script_pay_to_pubkey("00")
        assert isinstance(result, bool)

    def test_is_script_pay_to_pubkey_ecdsa(self):
        """Test detecting pay-to-pubkey-ecdsa scripts."""
        result = is_script_pay_to_pubkey_ecdsa("00")
        assert isinstance(result, bool)

    def test_is_script_pay_to_script_hash(self):
        """Test detecting pay-to-script-hash scripts."""
        result = is_script_pay_to_script_hash("00")
        assert isinstance(result, bool)
