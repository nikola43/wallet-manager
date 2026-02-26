use crate::error::{Result, WalletError};
use crate::wallet::{Chain, GeneratedWallet, WalletEntry};
use ed25519_dalek::SigningKey;
use rand::RngCore;

pub fn create() -> Result<GeneratedWallet> {
    let mut key_bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut key_bytes);
    let signing_key = SigningKey::from_bytes(&key_bytes);
    let address = bs58::encode(signing_key.verifying_key().as_bytes()).into_string();
    let private_key_hex = hex::encode(signing_key.to_bytes());

    let entry = WalletEntry {
        name: String::new(),
        chain: Chain::Solana,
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
    let mnemonic = bip39::Mnemonic::parse(mnemonic_phrase)
        .map_err(|e| WalletError::InvalidMnemonic(e.to_string()))?;

    let seed = mnemonic.to_seed("");
    let key_bytes: [u8; 32] = seed[..32]
        .try_into()
        .map_err(|_| WalletError::InvalidMnemonic("Seed too short".to_string()))?;

    let signing_key = SigningKey::from_bytes(&key_bytes);
    let address = bs58::encode(signing_key.verifying_key().as_bytes()).into_string();
    let private_key_hex = hex::encode(signing_key.to_bytes());

    let entry = WalletEntry {
        name: String::new(),
        chain: Chain::Solana,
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
    let key_bytes: [u8; 32] = bytes
        .try_into()
        .map_err(|_| WalletError::InvalidPrivateKey("Expected 32 bytes".to_string()))?;

    let signing_key = SigningKey::from_bytes(&key_bytes);
    let address = bs58::encode(signing_key.verifying_key().as_bytes()).into_string();

    Ok(WalletEntry {
        name: String::new(),
        chain: Chain::Solana,
        address,
        private_key_hex: key_hex.to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
        imported: true,
    })
}

pub fn sign_message(private_key_hex: &str, message: &str) -> Result<String> {
    use ed25519_dalek::Signer;

    let bytes = hex::decode(private_key_hex)?;
    let key_bytes: [u8; 32] = bytes
        .try_into()
        .map_err(|_| WalletError::InvalidPrivateKey("Expected 32 bytes".to_string()))?;

    let signing_key = SigningKey::from_bytes(&key_bytes);
    let signature = signing_key.sign(message.as_bytes());

    Ok(bs58::encode(signature.to_bytes()).into_string())
}

pub async fn get_balance(address: &str, rpc_url: &str) -> Result<String> {
    let client = reqwest::Client::new();

    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getBalance",
        "params": [address]
    });

    let resp = client
        .post(rpc_url)
        .json(&body)
        .send()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    if let Some(error) = json.get("error") {
        return Err(WalletError::Rpc(error.to_string()));
    }

    let lamports = json["result"]["value"]
        .as_u64()
        .ok_or_else(|| WalletError::Rpc("Unexpected response format".to_string()))?;

    let sol = lamports as f64 / 1_000_000_000.0;
    Ok(format!("{:.9} SOL", sol))
}
