use crate::error::{Result, WalletError};
use crate::wallet::{Chain, GeneratedWallet, WalletEntry};
use alloy::primitives::{Address, U256};
use alloy::providers::{Provider, ProviderBuilder};
use alloy::signers::local::PrivateKeySigner;
use alloy::signers::SignerSync;

/// Format a U256 wei value into a decimal string with the given number of decimals.
pub fn format_units(wei: U256, decimals: u8) -> String {
    let divisor = U256::from(10u64).pow(U256::from(decimals));
    let whole = wei / divisor;
    let remainder = wei % divisor;

    if remainder.is_zero() {
        format!("{}.0", whole)
    } else {
        let remainder_str = format!("{:0>width$}", remainder, width = decimals as usize);
        let trimmed = remainder_str.trim_end_matches('0');
        format!("{}.{}", whole, trimmed)
    }
}

pub fn create() -> Result<GeneratedWallet> {
    let signer = PrivateKeySigner::random();
    let address = format!("{}", signer.address());
    let private_key_hex = hex::encode(signer.credential().to_bytes());

    let entry = WalletEntry {
        name: String::new(),
        chain: Chain::Ethereum,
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
    use alloy::signers::local::MnemonicBuilder;
    use alloy::signers::local::coins_bip39::English;

    let signer = MnemonicBuilder::<English>::default()
        .phrase(mnemonic_phrase)
        .index(0)
        .map_err(|e| WalletError::InvalidMnemonic(e.to_string()))?
        .build()
        .map_err(|e| WalletError::InvalidMnemonic(e.to_string()))?;

    let address = format!("{}", signer.address());
    let private_key_hex = hex::encode(signer.credential().to_bytes());

    let entry = WalletEntry {
        name: String::new(),
        chain: Chain::Ethereum,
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
    let key_hex = key_hex.strip_prefix("0x").unwrap_or(key_hex);
    let signer: PrivateKeySigner = key_hex
        .parse()
        .map_err(|e: alloy::signers::local::LocalSignerError| {
            WalletError::InvalidPrivateKey(e.to_string())
        })?;

    let address = format!("{}", signer.address());

    Ok(WalletEntry {
        name: String::new(),
        chain: Chain::Ethereum,
        address,
        private_key_hex: key_hex.to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
        imported: true,
    })
}

pub fn import_keystore(path: &std::path::Path, keystore_password: &str) -> Result<WalletEntry> {
    let signer = PrivateKeySigner::decrypt_keystore(path, keystore_password)
        .map_err(|e| WalletError::InvalidPrivateKey(e.to_string()))?;

    let address = format!("{}", signer.address());
    let private_key_hex = hex::encode(signer.credential().to_bytes());

    Ok(WalletEntry {
        name: String::new(),
        chain: Chain::Ethereum,
        address,
        private_key_hex,
        created_at: chrono::Utc::now().to_rfc3339(),
        imported: true,
    })
}

pub fn sign_message(private_key_hex: &str, message: &str) -> Result<String> {
    let key_hex = private_key_hex.strip_prefix("0x").unwrap_or(private_key_hex);
    let signer: PrivateKeySigner = key_hex
        .parse()
        .map_err(|e: alloy::signers::local::LocalSignerError| {
            WalletError::InvalidPrivateKey(e.to_string())
        })?;

    let signature = signer
        .sign_message_sync(message.as_bytes())
        .map_err(|e: alloy::signers::Error| WalletError::Other(e.to_string()))?;

    Ok(format!("0x{}", hex::encode(signature.as_bytes())))
}

pub async fn get_balance(address: &str, rpc_url: &str) -> Result<String> {
    let url: reqwest::Url = rpc_url
        .parse()
        .map_err(|e| WalletError::Rpc(format!("Invalid RPC URL: {}", e)))?;

    let provider = ProviderBuilder::new().connect_http(url);

    let addr: Address = address
        .parse()
        .map_err(|e| WalletError::Other(format!("Invalid address: {}", e)))?;

    let balance = provider
        .get_balance(addr)
        .await
        .map_err(|e| WalletError::Rpc(e.to_string()))?;

    Ok(format!("{} ETH", format_units(balance, 18)))
}
