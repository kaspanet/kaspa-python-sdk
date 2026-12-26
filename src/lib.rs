mod address;
mod callback;
mod consensus;
mod crypto;
mod error;
mod macros;
mod rpc;
mod traits;
mod types;
mod wallet;

use pyo3::prelude::*;
use pyo3_stub_gen::define_stub_info_gatherer;

define_stub_info_gatherer!(stub_info);

/// The `kaspa` Python module.
///
/// Top-level entry point that registers all Rust-backed classes and functions
/// with Python. Also creates the `kaspa.exceptions` submodule for wallet
/// error types.
#[pymodule(gil_used = true)]
fn kaspa(py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Init logging bridge
    pyo3_log::init();

    // -------------------------------------------------------
    // kaspa module registrations
    // -------------------------------------------------------

    m.add_class::<address::PyAddress>()?;
    m.add_class::<address::PyAddressVersion>()?;

    m.add_class::<consensus::client::covenant::PyCovenantBinding>()?;
    m.add_class::<consensus::client::covenant::PyGenesisCovenantGroup>()?;
    m.add_class::<consensus::client::transaction::PyTransaction>()?;
    m.add_class::<consensus::client::input::PyTransactionInput>()?;
    m.add_class::<consensus::client::outpoint::PyTransactionOutpoint>()?;
    m.add_class::<consensus::client::output::PyTransactionOutput>()?;
    m.add_class::<consensus::client::utxo::PyUtxoEntry>()?;
    m.add_class::<consensus::client::utxo::PyUtxoEntries>()?;
    m.add_class::<consensus::client::utxo::PyUtxoEntryReference>()?;

    m.add_function(wrap_pyfunction!(
        consensus::client::utils::py_address_from_script_public_key,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        consensus::client::utils::py_pay_to_address_script,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        consensus::client::utils::py_pay_to_script_hash_script,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        consensus::client::utils::py_pay_to_script_hash_signature_script,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        consensus::client::utils::py_is_script_pay_to_pubkey,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        consensus::client::utils::py_is_script_pay_to_pubkey_ecdsa,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        consensus::client::utils::py_is_script_pay_to_script_hash,
        m
    )?)?;

    m.add_class::<consensus::core::hashing::PySighashType>()?;
    m.add_function(wrap_pyfunction!(
        consensus::core::hashing::py_covenant_id,
        m
    )?)?;
    m.add_class::<consensus::core::network::PyNetworkId>()?;
    m.add_class::<consensus::core::network::PyNetworkType>()?;
    m.add_class::<consensus::core::script_public_key::PyScriptPublicKey>()?;
    m.add_class::<consensus::core::tx::TransactionId>()?;

    m.add_class::<consensus::storage::PyConsensusStorage>()?;
    m.add_class::<consensus::storage::stores::PyDbAcceptanceDataStore>()?;
    m.add_class::<consensus::storage::stores::PyDbBlockTransactionsStore>()?;
    m.add_class::<consensus::storage::stores::PyDbDaaStore>()?;
    m.add_class::<consensus::storage::stores::PyDbDepthStore>()?;
    m.add_class::<consensus::storage::stores::PyDbGhostdagStore>()?;
    m.add_class::<consensus::storage::stores::PyDbHeadersStore>()?;
    m.add_class::<consensus::storage::stores::PyDbHeadersSelectedTipStore>()?;
    m.add_class::<consensus::storage::stores::PyDbPastPruningPointsStore>()?;
    m.add_class::<consensus::storage::stores::PyDbPruningStore>()?;
    m.add_class::<consensus::storage::stores::PyDbPruningSamplesStore>()?;
    m.add_class::<consensus::storage::stores::PyDbRelationsStore>()?;
    m.add_class::<consensus::storage::stores::PyDbSelectedChainStore>()?;
    m.add_class::<consensus::storage::stores::PyDbStatusesStore>()?;
    m.add_class::<consensus::storage::stores::PyDbTipsStore>()?;
    m.add_class::<consensus::storage::stores::PyDbUtxoDiffsStore>()?;
    m.add_class::<consensus::storage::stores::PyDbUtxoSetStore>()?;
    m.add_class::<consensus::storage::stores::PyDbVirtualStateStore>()?;
    m.add_class::<consensus::storage::stores::PyPruningMetaStores>()?;
    m.add_class::<consensus::storage::stores::PyVirtualStores>()?;

    m.add_class::<wallet::core::account::descriptor::PyAccountDescriptor>()?;
    m.add_class::<wallet::core::deterministic::PyAccountId>()?;
    m.add_class::<wallet::bip32::language::PyLanguage>()?;
    m.add_class::<wallet::bip32::phrase::PyMnemonic>()?;
    m.add_class::<wallet::core::account::kind::PyAccountKind>()?;
    m.add_function(wrap_pyfunction!(
        wallet::core::derivation::py_create_multisig_address,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::signer::py_sign_transaction,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::signer::py_create_input_signature,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::signer::py_compute_sighash,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::signer::py_sign_script_hash,
        m
    )?)?;

    m.add_function(wrap_pyfunction!(wallet::core::utils::py_kaspa_to_sompi, m)?)?;
    m.add_function(wrap_pyfunction!(wallet::core::utils::py_sompi_to_kaspa, m)?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::utils::py_sompi_to_kaspa_string_with_suffix,
        m
    )?)?;

    m.add_class::<crypto::txscript::builder::PyScriptBuilder>()?;
    m.add_class::<crypto::txscript::opcodes::PyOpcodes>()?;
    m.add_class::<crypto::hashes::PyHash>()?;

    m.add_class::<wallet::core::tx::generator::generator::PyGenerator>()?;
    m.add_class::<wallet::core::tx::generator::pending::PendingTransaction>()?;
    m.add_class::<wallet::core::tx::generator::summary::PyGeneratorSummary>()?;
    m.add_class::<wallet::core::utxo::balance::PyBalance>()?;
    m.add_class::<wallet::core::utxo::balance::PyBalanceStrings>()?;
    m.add_class::<wallet::core::utxo::context::PyUtxoContext>()?;
    m.add_class::<wallet::core::utxo::processor::PyUtxoProcessorEvent>()?;
    m.add_class::<wallet::core::utxo::processor::PyUtxoProcessor>()?;

    m.add_class::<wallet::core::tx::fees::PyFees>()?;
    m.add_class::<wallet::core::tx::fees::PyFeeSource>()?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::mass::py_maximum_standard_transaction_mass,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::mass::py_calculate_unsigned_transaction_fee,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::mass::py_calculate_unsigned_transaction_mass,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::mass::py_calculate_storage_mass,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::mass::py_update_unsigned_transaction_mass,
        m
    )?)?;

    m.add_class::<wallet::core::tx::payment::PyPaymentOutput>()?;

    m.add_function(wrap_pyfunction!(
        wallet::core::tx::utils::py_create_transaction,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::utils::py_create_transactions,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::tx::utils::py_estimate_transactions,
        m
    )?)?;

    m.add_class::<rpc::encoding::PyEncoding>()?;
    m.add_class::<rpc::wrpc::resolver::PyResolver>()?;
    m.add_class::<rpc::wrpc::client::PyNotificationEvent>()?;
    m.add_class::<rpc::wrpc::client::PyRpcClient>()?;

    m.add_function(wrap_pyfunction!(wallet::core::message::py_sign_message, m)?)?;
    m.add_function(wrap_pyfunction!(
        wallet::core::message::py_verify_message,
        m
    )?)?;
    m.add_class::<wallet::core::events::PyWalletEventType>()?;
    m.add_class::<wallet::core::api::message::PyAccountsDiscoveryKind>()?;
    m.add_class::<wallet::core::api::message::PyCommitRevealAddressKind>()?;
    m.add_class::<wallet::core::api::message::PyNewAddressKind>()?;
    m.add_class::<wallet::core::storage::interface::PyWalletDescriptor>()?;
    m.add_class::<wallet::core::storage::keydata::PyPrvKeyDataId>()?;
    m.add_class::<wallet::core::storage::keydata::PyPrvKeyDataInfo>()?;
    m.add_class::<wallet::core::storage::keydata::PyPrvKeyDataVariantKind>()?;
    m.add_class::<wallet::core::storage::transaction::PyTransactionKind>()?;
    m.add_class::<wallet::core::wallet::PyWallet>()?;

    m.add_class::<wallet::keys::derivation::PyDerivationPath>()?;
    m.add_class::<wallet::keys::keypair::PyKeypair>()?;
    m.add_class::<wallet::keys::privatekey::PyPrivateKey>()?;
    m.add_class::<wallet::keys::privkeygen::PyPrivateKeyGenerator>()?;
    m.add_class::<wallet::keys::publickey::PyPublicKey>()?;
    m.add_class::<wallet::keys::pubkeygen::PyPublicKeyGenerator>()?;
    m.add_class::<wallet::keys::publickey::PyXOnlyPublicKey>()?;
    m.add_class::<wallet::keys::xprv::PyXPrv>()?;
    m.add_class::<wallet::keys::xpub::PyXPub>()?;

    // -------------------------------------------------------
    // exceptions (`kaspad.exceptions`) submodule
    // -------------------------------------------------------

    // Create exceptions submodule
    let exceptions = PyModule::new(py, "exceptions")?;
    m.add_submodule(&exceptions)?;

    // Registrations to exceptions submodule
    wallet::core::error::register_exceptions(&exceptions)?;
    consensus::storage::error::register_exceptions(&exceptions)?;

    // Register in sys.modules
    // Required for `from kaspa.exceptions import ...` to work
    py.import("sys")?
        .getattr("modules")?
        .set_item("kaspa.exceptions", &exceptions)?;

    Ok(())
}
