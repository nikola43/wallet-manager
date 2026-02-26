use crate::error::{Result, WalletError};
use crate::wallet::{Chain, GeneratedWallet, WalletEntry};
use bitcoin::hashes::Hash as _;
use bitcoin::secp256k1::{Secp256k1, SecretKey};
use bitcoin::{Address, CompressedPublicKey, Network, NetworkKind};

/// Derive a P2WPKH address from a secret key.
fn address_from_secret_key(
    secp: &Secp256k1<bitcoin::secp256k1::All>,
    secret_key: &SecretKey,
) -> String {
    let pubkey = bitcoin::secp256k1::PublicKey::from_secret_key(secp, secret_key);
    let compressed = CompressedPublicKey(pubkey);
    let address = Address::p2wpkh(&compressed, Network::Bitcoin);
    address.to_string()
}

pub fn create() -> Result<GeneratedWallet> {
    let secp = Secp256k1::new();
    let (secret_key, _public_key) =
        secp.generate_keypair(&mut bitcoin::secp256k1::rand::thread_rng());

    let address = address_from_secret_key(&secp, &secret_key);
    let private_key_hex = hex::encode(secret_key.secret_bytes());

    let entry = WalletEntry {
        name: String::new(),
        chain: Chain::Bitcoin,
        address,
        private_key_hex,
        created_at: chrono::Utc::now().to_rfc3339(),
        imported: false,
    };

    Ok(GeneratedWallet {
        entry,
        mnemonic: None,
    })
}

pub fn create_from_mnemonic(mnemonic_phrase: &str) -> Result<GeneratedWallet> {
    use bitcoin::bip32::{DerivationPath, Xpriv};

    let mnemonic = bip39::Mnemonic::parse(mnemonic_phrase)
        .map_err(|e| WalletError::InvalidMnemonic(e.to_string()))?;

    let seed = mnemonic.to_seed("");

    let secp = Secp256k1::new();
    let master = Xpriv::new_master(NetworkKind::Main, &seed)
        .map_err(|e| WalletError::InvalidMnemonic(e.to_string()))?;

    // BIP-84 derivation path for native segwit: m/84'/0'/0'/0/0
    let path: DerivationPath = "m/84'/0'/0'/0/0"
        .parse()
        .map_err(|e: bitcoin::bip32::Error| WalletError::Other(e.to_string()))?;

    let child = master
        .derive_priv(&secp, &path)
        .map_err(|e| WalletError::Other(e.to_string()))?;

    let private_key = child.to_priv();
    let address = address_from_secret_key(&secp, &private_key.inner);
    let private_key_hex = hex::encode(private_key.inner.secret_bytes());

    let entry = WalletEntry {
        name: String::new(),
        chain: Chain::Bitcoin,
        address,
        private_key_hex,
        created_at: chrono::Utc::now().to_rfc3339(),
        imported: false,
    };

    Ok(GeneratedWallet {
        entry,
        mnemonic: Some(mnemonic_phrase.to_string()),
    })
}

pub fn import_private_key(key_hex: &str) -> Result<WalletEntry> {
    let bytes = hex::decode(key_hex)?;
    let secret_key = SecretKey::from_slice(&bytes)
        .map_err(|e| WalletError::InvalidPrivateKey(e.to_string()))?;

    let secp = Secp256k1::new();
    let address = address_from_secret_key(&secp, &secret_key);

    Ok(WalletEntry {
        name: String::new(),
        chain: Chain::Bitcoin,
        address,
        private_key_hex: key_hex.to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
        imported: true,
    })
}

pub fn sign_message(private_key_hex: &str, message: &str) -> Result<String> {
    use base64::Engine;
    use bitcoin::sign_message::signed_msg_hash;

    let bytes = hex::decode(private_key_hex)?;
    let secret_key = SecretKey::from_slice(&bytes)
        .map_err(|e| WalletError::InvalidPrivateKey(e.to_string()))?;

    let secp = Secp256k1::new();
    let msg_hash = signed_msg_hash(message);
    let msg = bitcoin::secp256k1::Message::from_digest(*msg_hash.as_byte_array());
    let sig = secp.sign_ecdsa_recoverable(&msg, &secret_key);

    let (recovery_id, data) = sig.serialize_compact();
    let mut serialized = [0u8; 65];
    // Recovery flag: 27 + recovery_id + 4 (compressed)
    serialized[0] = 27 + recovery_id.to_i32() as u8 + 4;
    serialized[1..].copy_from_slice(&data);

    Ok(base64::engine::general_purpose::STANDARD.encode(serialized))
}

pub async fn get_balance(address: &str, _rpc_url: &str) -> Result<String> {
    let url = format!("https://blockstream.info/api/address/{}", address);

    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let funded = json["chain_stats"]["funded_txo_sum"]
        .as_u64()
        .unwrap_or(0);
    let spent = json["chain_stats"]["spent_txo_sum"]
        .as_u64()
        .unwrap_or(0);

    let satoshis = funded.saturating_sub(spent);
    let btc = satoshis as f64 / 100_000_000.0;
    Ok(format!("{:.8} BTC", btc))
}
