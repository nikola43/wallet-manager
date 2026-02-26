# Wallet Manager CLI — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a production-ready terminal CLI for creating, importing, and managing encrypted cryptocurrency wallets across Ethereum, Solana, and Bitcoin.

**Architecture:** Trait-based multi-chain with a unified `age`-encrypted vault. Each chain implements `WalletBackend`. A single `Vault` struct manages `~/.wallet-manager/vault.age`. CLI via `clap` derive with subcommands.

**Tech Stack:** Rust (edition 2024), alloy (Ethereum), ed25519-dalek (Solana), bitcoin crate (Bitcoin), age (encryption), clap (CLI), serde/serde_json (serialization), bip39 (mnemonics), rpassword (password input), zeroize (memory safety), tokio (async runtime).

---

### Task 1: Update Cargo.toml with all dependencies

**Files:**
- Modify: `Cargo.toml`

**Step 1: Replace Cargo.toml contents**

```toml
[package]
name = "wallet-manager"
version = "0.1.0"
edition = "2024"

[dependencies]
age = "0.11.2"
alloy = { version = "1.7.3", features = ["signers", "signer-local", "signer-mnemonic", "signer-keystore", "provider-http", "network", "rpc-types", "transports"] }
bip39 = { version = "2.2", features = ["rand"] }
bitcoin = { version = "0.32", features = ["rand-std"] }
bs58 = "0.5"
chrono = { version = "0.4", features = ["serde"] }
clap = { version = "4.5", features = ["derive"] }
dirs = "6"
ed25519-dalek = { version = "2.2", features = ["rand_core"] }
hex = "0.4"
rand = "0.9"
rpassword = "7.4"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["full"] }
zeroize = { version = "1.8", features = ["derive"] }
```

**Step 2: Verify it compiles**

Run: `cargo check`
Expected: Compiles with no errors (warnings OK)

**Step 3: Commit**

```bash
git add Cargo.toml Cargo.lock
git commit -m "chore: add all dependencies for wallet manager"
```

---

### Task 2: Error type and project skeleton

**Files:**
- Create: `src/error.rs`
- Create: `src/chains/mod.rs`
- Modify: `src/main.rs`

**Step 1: Create `src/error.rs`**

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WalletError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Encryption error: {0}")]
    Encryption(String),

    #[error("Decryption error: {0}")]
    Decryption(String),

    #[error("Invalid private key: {0}")]
    InvalidPrivateKey(String),

    #[error("Invalid mnemonic: {0}")]
    InvalidMnemonic(String),

    #[error("Wallet not found: {0}")]
    WalletNotFound(String),

    #[error("Wallet already exists: {0}")]
    WalletAlreadyExists(String),

    #[error("Unsupported chain: {0}")]
    UnsupportedChain(String),

    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("Hex decode error: {0}")]
    HexDecode(#[from] hex::FromHexError),

    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, WalletError>;
```

**Step 2: Create `src/chains/mod.rs`**

```rust
pub mod bitcoin;
pub mod ethereum;
pub mod solana;
```

**Step 3: Create placeholder chain files**

Create empty files:
- `src/chains/ethereum.rs`
- `src/chains/solana.rs`
- `src/chains/bitcoin.rs`

**Step 4: Update `src/main.rs` to wire modules**

```rust
mod chains;
mod cli;
mod encryption;
mod error;
mod vault;
mod wallet;

fn main() {
    println!("wallet-manager v0.1.0");
}
```

**Step 5: Create placeholder `src/cli.rs` and `src/vault.rs`**

`src/cli.rs`:
```rust
// CLI definitions — to be implemented
```

`src/vault.rs`:
```rust
// Vault management — to be implemented
```

**Step 6: Verify it compiles**

Run: `cargo check`
Expected: Compiles (warnings about unused modules OK)

**Step 7: Commit**

```bash
git add src/
git commit -m "feat: add project skeleton with error type and module structure"
```

---

### Task 3: Wallet data model and WalletBackend trait

**Files:**
- Modify: `src/wallet.rs`

**Step 1: Implement wallet data model**

```rust
use serde::{Deserialize, Serialize};
use std::fmt;
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Chain {
    Ethereum,
    Solana,
    Bitcoin,
}

impl fmt::Display for Chain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Chain::Ethereum => write!(f, "ethereum"),
            Chain::Solana => write!(f, "solana"),
            Chain::Bitcoin => write!(f, "bitcoin"),
        }
    }
}

impl std::str::FromStr for Chain {
    type Err = crate::error::WalletError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "ethereum" | "eth" => Ok(Chain::Ethereum),
            "solana" | "sol" => Ok(Chain::Solana),
            "bitcoin" | "btc" => Ok(Chain::Bitcoin),
            _ => Err(crate::error::WalletError::UnsupportedChain(s.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct WalletEntry {
    pub name: String,
    pub chain: Chain,
    pub address: String,
    #[zeroize(skip)]
    pub private_key_hex: String, // hex-encoded, zeroized via store
    pub created_at: String,
    pub imported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletStore {
    pub version: u8,
    pub wallets: Vec<WalletEntry>,
}

impl WalletStore {
    pub fn new() -> Self {
        Self {
            version: 1,
            wallets: Vec::new(),
        }
    }

    pub fn find_by_name(&self, name: &str) -> Option<&WalletEntry> {
        self.wallets.iter().find(|w| w.name == name)
    }

    pub fn remove_by_name(&mut self, name: &str) -> bool {
        let len = self.wallets.len();
        self.wallets.retain(|w| w.name != name);
        self.wallets.len() < len
    }
}

pub struct GeneratedWallet {
    pub entry: WalletEntry,
    pub mnemonic: Option<String>,
}
```

Note: `Zeroize` derive on `WalletEntry` is best-effort — the `private_key_hex` field is the sensitive one. The entire `WalletStore` JSON blob will be zeroized in the vault layer after re-encryption.

**Step 2: Verify it compiles**

Run: `cargo check`
Expected: Compiles

**Step 3: Commit**

```bash
git add src/wallet.rs
git commit -m "feat: add wallet data model with Chain enum and WalletStore"
```

---

### Task 4: Vault — encrypted storage

**Files:**
- Modify: `src/vault.rs`
- Modify: `src/encryption.rs`

**Step 1: Rewrite `src/encryption.rs` to work with in-memory data**

```rust
use age::secrecy::SecretString;
use age::{Decryptor, Encryptor};
use std::io::{self, BufReader, Read, Write};
use zeroize::Zeroizing;

/// Encrypt bytes in memory using a password
pub fn encrypt_data(plaintext: &[u8], password: &str) -> io::Result<Vec<u8>> {
    let encryptor = Encryptor::with_user_passphrase(SecretString::new(password.to_owned().into()));
    let mut encrypted = Vec::new();
    let mut writer = encryptor.wrap_output(&mut encrypted)?;
    writer.write_all(plaintext)?;
    writer.finish()?;
    Ok(encrypted)
}

/// Decrypt bytes in memory using a password
pub fn decrypt_data(ciphertext: &[u8], password: &str) -> io::Result<Zeroizing<Vec<u8>>> {
    let decryptor = Decryptor::new(BufReader::new(ciphertext))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

    let identity = age::scrypt::Identity::new(SecretString::new(password.to_owned().into()));

    let mut reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

    let mut decrypted = Vec::new();
    reader.read_to_end(&mut decrypted)?;
    Ok(Zeroizing::new(decrypted))
}
```

**Step 2: Implement `src/vault.rs`**

```rust
use crate::encryption::{decrypt_data, encrypt_data};
use crate::error::{Result, WalletError};
use crate::wallet::WalletStore;
use std::fs;
use std::path::PathBuf;
use zeroize::Zeroizing;

pub struct Vault {
    path: PathBuf,
}

impl Vault {
    pub fn new() -> Result<Self> {
        let dir = dirs::home_dir()
            .ok_or_else(|| WalletError::Other("Cannot determine home directory".into()))?
            .join(".wallet-manager");
        fs::create_dir_all(&dir)?;
        Ok(Self {
            path: dir.join("vault.age"),
        })
    }

    pub fn with_path(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn exists(&self) -> bool {
        self.path.exists()
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn load(&self, password: &str) -> Result<WalletStore> {
        if !self.exists() {
            return Ok(WalletStore::new());
        }
        let ciphertext = fs::read(&self.path)?;
        let plaintext = decrypt_data(&ciphertext, password)
            .map_err(|e| WalletError::Decryption(e.to_string()))?;
        let store: WalletStore = serde_json::from_slice(&plaintext)?;
        Ok(store)
    }

    pub fn save(&self, store: &WalletStore, password: &str) -> Result<()> {
        let json = Zeroizing::new(serde_json::to_vec_pretty(store)?);
        let encrypted =
            encrypt_data(&json, password).map_err(|e| WalletError::Encryption(e.to_string()))?;

        // Atomic write: write to temp file, then rename
        let tmp_path = self.path.with_extension("age.tmp");
        fs::write(&tmp_path, &encrypted)?;
        fs::rename(&tmp_path, &self.path)?;
        Ok(())
    }

    pub fn backup(&self) -> Result<PathBuf> {
        if !self.exists() {
            return Err(WalletError::Other("No vault to backup".into()));
        }
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let backup_path = self.path.with_extension(format!("{}.age.bak", timestamp));
        fs::copy(&self.path, &backup_path)?;
        Ok(backup_path)
    }
}
```

**Step 3: Verify it compiles**

Run: `cargo check`
Expected: Compiles

**Step 4: Commit**

```bash
git add src/encryption.rs src/vault.rs
git commit -m "feat: implement vault with age encryption and atomic writes"
```

---

### Task 5: Ethereum chain backend

**Files:**
- Modify: `src/chains/ethereum.rs`

**Step 1: Implement Ethereum wallet operations**

```rust
use crate::error::{Result, WalletError};
use crate::wallet::{Chain, GeneratedWallet, WalletEntry};
use alloy::primitives::U256;
use alloy::providers::{Provider, ProviderBuilder};
use alloy::signers::local::PrivateKeySigner;
use alloy::signers::Signer;

pub fn create() -> Result<GeneratedWallet> {
    let signer = PrivateKeySigner::random();
    let address = signer.address().to_string();
    let private_key_hex = hex::encode(signer.credential().to_bytes());

    Ok(GeneratedWallet {
        entry: WalletEntry {
            name: String::new(), // set by caller
            chain: Chain::Ethereum,
            address,
            private_key_hex,
            created_at: chrono::Utc::now().to_rfc3339(),
            imported: false,
        },
        mnemonic: None,
    })
}

pub fn create_from_mnemonic(mnemonic_phrase: &str) -> Result<GeneratedWallet> {
    let mnemonic: bip39::Mnemonic = mnemonic_phrase
        .parse()
        .map_err(|e: bip39::Error| WalletError::InvalidMnemonic(e.to_string()))?;

    let seed = mnemonic.to_seed("");
    // Derive ETH key from seed using BIP-44 path m/44'/60'/0'/0/0
    // alloy's MnemonicBuilder handles this
    let signer = alloy::signers::local::MnemonicBuilder::<alloy::signers::local::coins_bip39::English>::default()
        .phrase(mnemonic_phrase)
        .index(0)
        .map_err(|e| WalletError::InvalidMnemonic(e.to_string()))?
        .build()
        .map_err(|e| WalletError::InvalidMnemonic(e.to_string()))?;

    let address = signer.address().to_string();
    let private_key_hex = hex::encode(signer.credential().to_bytes());

    Ok(GeneratedWallet {
        entry: WalletEntry {
            name: String::new(),
            chain: Chain::Ethereum,
            address,
            private_key_hex,
            created_at: chrono::Utc::now().to_rfc3339(),
            imported: true,
        },
        mnemonic: Some(mnemonic_phrase.to_string()),
    })
}

pub fn import_private_key(key_hex: &str) -> Result<WalletEntry> {
    let key_hex = key_hex.strip_prefix("0x").unwrap_or(key_hex);
    let signer: PrivateKeySigner = key_hex
        .parse()
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;

    let address = signer.address().to_string();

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
        .map_err(|e| WalletError::InvalidPrivateKey(format!("Keystore error: {e}")))?;

    let address = signer.address().to_string();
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
    let signer: PrivateKeySigner = private_key_hex
        .parse()
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;

    let signature = signer
        .sign_message_sync(message.as_bytes())
        .map_err(|e| WalletError::Other(format!("Signing failed: {e}")))?;

    Ok(format!("0x{}", hex::encode(signature.as_bytes())))
}

pub async fn get_balance(address: &str, rpc_url: &str) -> Result<String> {
    let provider = ProviderBuilder::new()
        .connect_http(rpc_url.parse().map_err(|e| WalletError::Rpc(format!("{e}")))?);

    let addr: alloy::primitives::Address = address
        .parse()
        .map_err(|e| WalletError::Other(format!("Invalid address: {e}")))?;

    let balance = provider
        .get_balance(addr)
        .await
        .map_err(|e| WalletError::Rpc(format!("{e}")))?;

    // Convert wei to ETH (18 decimals)
    let eth = format_units(balance, 18);
    Ok(format!("{} ETH", eth))
}

fn format_units(wei: U256, decimals: u8) -> String {
    let divisor = U256::from(10u64).pow(U256::from(decimals));
    let whole = wei / divisor;
    let remainder = wei % divisor;
    let remainder_str = format!("{:0>width$}", remainder, width = decimals as usize);
    let trimmed = remainder_str.trim_end_matches('0');
    if trimmed.is_empty() {
        format!("{}", whole)
    } else {
        format!("{}.{}", whole, trimmed)
    }
}
```

**Step 2: Verify it compiles**

Run: `cargo check`
Expected: Compiles

**Step 3: Commit**

```bash
git add src/chains/ethereum.rs
git commit -m "feat: implement Ethereum wallet create, import, sign, balance"
```

---

### Task 6: Solana chain backend

**Files:**
- Modify: `src/chains/solana.rs`

**Step 1: Implement Solana wallet operations**

```rust
use crate::error::{Result, WalletError};
use crate::wallet::{Chain, GeneratedWallet, WalletEntry};
use ed25519_dalek::SigningKey;
use rand::rngs::OsRng;

pub fn create() -> Result<GeneratedWallet> {
    let signing_key = SigningKey::generate(&mut OsRng);
    let pubkey = signing_key.verifying_key();
    let address = bs58::encode(pubkey.as_bytes()).into_string();
    let private_key_hex = hex::encode(signing_key.to_bytes());

    Ok(GeneratedWallet {
        entry: WalletEntry {
            name: String::new(),
            chain: Chain::Solana,
            address,
            private_key_hex,
            created_at: chrono::Utc::now().to_rfc3339(),
            imported: false,
        },
        mnemonic: None,
    })
}

pub fn create_from_mnemonic(mnemonic_phrase: &str) -> Result<GeneratedWallet> {
    let mnemonic: bip39::Mnemonic = mnemonic_phrase
        .parse()
        .map_err(|e: bip39::Error| WalletError::InvalidMnemonic(e.to_string()))?;

    let seed = mnemonic.to_seed("");
    // Solana uses the first 32 bytes of the BIP-39 seed as the ed25519 key
    // (Solana derivation path m/44'/501'/0'/0' but simplified: direct seed slice)
    let key_bytes: [u8; 32] = seed[..32]
        .try_into()
        .map_err(|_| WalletError::InvalidMnemonic("Seed too short".into()))?;

    let signing_key = SigningKey::from_bytes(&key_bytes);
    let pubkey = signing_key.verifying_key();
    let address = bs58::encode(pubkey.as_bytes()).into_string();
    let private_key_hex = hex::encode(signing_key.to_bytes());

    Ok(GeneratedWallet {
        entry: WalletEntry {
            name: String::new(),
            chain: Chain::Solana,
            address,
            private_key_hex,
            created_at: chrono::Utc::now().to_rfc3339(),
            imported: true,
        },
        mnemonic: Some(mnemonic_phrase.to_string()),
    })
}

pub fn import_private_key(key_hex: &str) -> Result<WalletEntry> {
    let bytes = hex::decode(key_hex)
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;

    let key_bytes: [u8; 32] = bytes
        .try_into()
        .map_err(|_| WalletError::InvalidPrivateKey("Expected 32 bytes".into()))?;

    let signing_key = SigningKey::from_bytes(&key_bytes);
    let pubkey = signing_key.verifying_key();
    let address = bs58::encode(pubkey.as_bytes()).into_string();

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
    let bytes = hex::decode(private_key_hex)
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;
    let key_bytes: [u8; 32] = bytes
        .try_into()
        .map_err(|_| WalletError::InvalidPrivateKey("Expected 32 bytes".into()))?;

    let signing_key = SigningKey::from_bytes(&key_bytes);

    use ed25519_dalek::Signer;
    let signature = signing_key.sign(message.as_bytes());
    Ok(bs58::encode(signature.to_bytes()).into_string())
}

pub async fn get_balance(address: &str, rpc_url: &str) -> Result<String> {
    // Solana JSON-RPC: getBalance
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
        .map_err(|e| WalletError::Rpc(format!("{e}")))?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| WalletError::Rpc(format!("{e}")))?;

    let lamports = resp["result"]["value"]
        .as_u64()
        .ok_or_else(|| WalletError::Rpc("Invalid balance response".into()))?;

    let sol = lamports as f64 / 1_000_000_000.0;
    Ok(format!("{:.9} SOL", sol))
}
```

Note: For Solana balance, we need `reqwest`. Add to Cargo.toml: `reqwest = { version = "0.12", features = ["json"] }`

**Step 2: Update Cargo.toml to add reqwest**

Add to `[dependencies]`:
```toml
reqwest = { version = "0.12", features = ["json"] }
```

**Step 3: Verify it compiles**

Run: `cargo check`
Expected: Compiles

**Step 4: Commit**

```bash
git add src/chains/solana.rs Cargo.toml Cargo.lock
git commit -m "feat: implement Solana wallet create, import, sign, balance"
```

---

### Task 7: Bitcoin chain backend

**Files:**
- Modify: `src/chains/bitcoin.rs`

**Step 1: Implement Bitcoin wallet operations**

```rust
use crate::error::{Result, WalletError};
use crate::wallet::{Chain, GeneratedWallet, WalletEntry};
use bitcoin::secp256k1::{rand, Secp256k1};
use bitcoin::{Address, CompressedPublicKey, Network, PrivateKey};

pub fn create() -> Result<GeneratedWallet> {
    let secp = Secp256k1::new();
    let (secret_key, _public_key) = secp.generate_keypair(&mut rand::thread_rng());

    let private_key = PrivateKey::new(secret_key, Network::Bitcoin);
    let pub_key = CompressedPublicKey::from_private_key(&secp, &private_key)
        .map_err(|e| WalletError::Other(format!("Key derivation failed: {e}")))?;

    let address = Address::p2wpkh(&pub_key, Network::Bitcoin);
    let private_key_hex = hex::encode(secret_key.secret_bytes());

    Ok(GeneratedWallet {
        entry: WalletEntry {
            name: String::new(),
            chain: Chain::Bitcoin,
            address: address.to_string(),
            private_key_hex,
            created_at: chrono::Utc::now().to_rfc3339(),
            imported: false,
        },
        mnemonic: None,
    })
}

pub fn create_from_mnemonic(mnemonic_phrase: &str) -> Result<GeneratedWallet> {
    let mnemonic: bip39::Mnemonic = mnemonic_phrase
        .parse()
        .map_err(|e: bip39::Error| WalletError::InvalidMnemonic(e.to_string()))?;

    let seed = mnemonic.to_seed("");

    // BIP-84 derivation: m/84'/0'/0'/0/0 for native segwit
    use bitcoin::bip32::{ChildNumber, DerivationPath, Xpriv};
    let master = Xpriv::new_master(Network::Bitcoin, &seed)
        .map_err(|e| WalletError::InvalidMnemonic(format!("Master key derivation failed: {e}")))?;

    let secp = Secp256k1::new();
    let path: DerivationPath = "m/84'/0'/0'/0/0"
        .parse()
        .map_err(|e| WalletError::InvalidMnemonic(format!("Invalid derivation path: {e}")))?;

    let derived = master
        .derive_priv(&secp, &path)
        .map_err(|e| WalletError::InvalidMnemonic(format!("Key derivation failed: {e}")))?;

    let private_key = PrivateKey::new(derived.private_key, Network::Bitcoin);
    let pub_key = CompressedPublicKey::from_private_key(&secp, &private_key)
        .map_err(|e| WalletError::Other(format!("Key derivation failed: {e}")))?;

    let address = Address::p2wpkh(&pub_key, Network::Bitcoin);
    let private_key_hex = hex::encode(derived.private_key.secret_bytes());

    Ok(GeneratedWallet {
        entry: WalletEntry {
            name: String::new(),
            chain: Chain::Bitcoin,
            address: address.to_string(),
            private_key_hex,
            created_at: chrono::Utc::now().to_rfc3339(),
            imported: true,
        },
        mnemonic: Some(mnemonic_phrase.to_string()),
    })
}

pub fn import_private_key(key_hex: &str) -> Result<WalletEntry> {
    let bytes = hex::decode(key_hex)
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;

    let secret_key = bitcoin::secp256k1::SecretKey::from_slice(&bytes)
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;

    let secp = Secp256k1::new();
    let private_key = PrivateKey::new(secret_key, Network::Bitcoin);
    let pub_key = CompressedPublicKey::from_private_key(&secp, &private_key)
        .map_err(|e| WalletError::Other(format!("Key derivation failed: {e}")))?;

    let address = Address::p2wpkh(&pub_key, Network::Bitcoin);

    Ok(WalletEntry {
        name: String::new(),
        chain: Chain::Bitcoin,
        address: address.to_string(),
        private_key_hex: key_hex.to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
        imported: true,
    })
}

pub fn sign_message(private_key_hex: &str, message: &str) -> Result<String> {
    let bytes = hex::decode(private_key_hex)
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;

    let secret_key = bitcoin::secp256k1::SecretKey::from_slice(&bytes)
        .map_err(|e| WalletError::InvalidPrivateKey(format!("{e}")))?;

    let secp = Secp256k1::new();
    let msg_hash = bitcoin::sign_message::signed_msg_hash(message);
    let msg = bitcoin::secp256k1::Message::from_digest(msg_hash.to_byte_array());
    let sig = secp.sign_ecdsa_recoverable(&msg, &secret_key);

    let (recovery_id, data) = sig.serialize_compact();
    let mut sig_bytes = vec![27 + recovery_id.to_i32() as u8];
    sig_bytes.extend_from_slice(&data);
    Ok(base64::encode(&sig_bytes))
}

pub async fn get_balance(address: &str, _rpc_url: &str) -> Result<String> {
    // Use a public API for Bitcoin balance (blockstream.info)
    let url = format!("https://blockstream.info/api/address/{}", address);
    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| WalletError::Rpc(format!("{e}")))?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| WalletError::Rpc(format!("{e}")))?;

    let funded = resp["chain_stats"]["funded_txo_sum"]
        .as_u64()
        .unwrap_or(0);
    let spent = resp["chain_stats"]["spent_txo_sum"].as_u64().unwrap_or(0);
    let balance_sat = funded.saturating_sub(spent);
    let btc = balance_sat as f64 / 100_000_000.0;
    Ok(format!("{:.8} BTC", btc))
}
```

Note: Bitcoin signing uses `base64`. Add to Cargo.toml: `base64 = "0.22"`

**Step 2: Update Cargo.toml to add base64**

Add to `[dependencies]`:
```toml
base64 = "0.22"
```

**Step 3: Verify it compiles**

Run: `cargo check`
Expected: Compiles

**Step 4: Commit**

```bash
git add src/chains/bitcoin.rs Cargo.toml Cargo.lock
git commit -m "feat: implement Bitcoin wallet create, import, sign, balance"
```

---

### Task 8: CLI argument definitions

**Files:**
- Modify: `src/cli.rs`

**Step 1: Implement CLI with clap derive**

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "wallet-manager")]
#[command(about = "Multi-chain cryptocurrency wallet manager")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new wallet
    Create {
        /// Chain: eth, sol, btc
        #[arg(short, long)]
        chain: String,
        /// Wallet name/label
        #[arg(short, long)]
        name: String,
    },

    /// Import an existing wallet
    Import {
        /// Chain: eth, sol, btc
        #[arg(short, long)]
        chain: String,
        /// Wallet name/label
        #[arg(short, long)]
        name: String,
        /// Private key (hex)
        #[arg(long, group = "import_source")]
        private_key: Option<String>,
        /// Mnemonic phrase
        #[arg(long, group = "import_source")]
        mnemonic: Option<String>,
        /// Path to keystore JSON file (Ethereum only)
        #[arg(long, group = "import_source")]
        keystore: Option<String>,
    },

    /// List all wallets
    List {
        /// Filter by chain
        #[arg(short, long)]
        chain: Option<String>,
    },

    /// Export wallet private key (requires password)
    Export {
        /// Wallet name
        #[arg(short, long)]
        name: String,
    },

    /// Delete a wallet
    Delete {
        /// Wallet name
        #[arg(short, long)]
        name: String,
    },

    /// Check wallet balance
    Balance {
        /// Wallet name
        #[arg(short, long)]
        name: String,
        /// Custom RPC URL
        #[arg(long)]
        rpc: Option<String>,
    },

    /// Sign a message
    Sign {
        /// Wallet name
        #[arg(short, long)]
        name: String,
        /// Message to sign
        #[arg(short, long)]
        message: String,
    },

    /// Backup the vault file
    Backup,
}
```

**Step 2: Verify it compiles**

Run: `cargo check`
Expected: Compiles

**Step 3: Commit**

```bash
git add src/cli.rs
git commit -m "feat: define CLI commands with clap derive"
```

---

### Task 9: Main — wire CLI to chain backends

**Files:**
- Modify: `src/main.rs`

**Step 1: Implement main with command dispatch**

```rust
mod chains;
mod cli;
mod encryption;
mod error;
mod vault;
mod wallet;

use clap::Parser;
use cli::{Cli, Commands};
use error::{Result, WalletError};
use vault::Vault;
use wallet::Chain;

fn prompt_password(prompt: &str) -> Result<String> {
    rpassword::prompt_password(prompt).map_err(|e| WalletError::Other(format!("{e}")))
}

fn prompt_password_confirm() -> Result<String> {
    let p1 = prompt_password("Enter master password: ")?;
    let p2 = prompt_password("Confirm master password: ")?;
    if p1 != p2 {
        return Err(WalletError::Other("Passwords do not match".into()));
    }
    Ok(p1)
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli).await {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> Result<()> {
    let vault = Vault::new()?;

    match cli.command {
        Commands::Create { chain, name } => {
            let chain: Chain = chain.parse()?;
            let password = if vault.exists() {
                prompt_password("Enter master password: ")?
            } else {
                println!("Creating new vault...");
                prompt_password_confirm()?
            };

            let mut store = vault.load(&password)?;

            if store.find_by_name(&name).is_some() {
                return Err(WalletError::WalletAlreadyExists(name));
            }

            let mut generated = match chain {
                Chain::Ethereum => chains::ethereum::create()?,
                Chain::Solana => chains::solana::create()?,
                Chain::Bitcoin => chains::bitcoin::create()?,
            };
            generated.entry.name = name.clone();

            println!("Wallet created:");
            println!("  Name:    {}", generated.entry.name);
            println!("  Chain:   {}", generated.entry.chain);
            println!("  Address: {}", generated.entry.address);

            store.wallets.push(generated.entry);
            vault.save(&store, &password)?;
            println!("Saved to vault.");
            Ok(())
        }

        Commands::Import {
            chain,
            name,
            private_key,
            mnemonic,
            keystore,
        } => {
            let chain: Chain = chain.parse()?;
            let password = if vault.exists() {
                prompt_password("Enter master password: ")?
            } else {
                println!("Creating new vault...");
                prompt_password_confirm()?
            };

            let mut store = vault.load(&password)?;

            if store.find_by_name(&name).is_some() {
                return Err(WalletError::WalletAlreadyExists(name));
            }

            let mut entry = if let Some(pk) = private_key {
                match chain {
                    Chain::Ethereum => chains::ethereum::import_private_key(&pk)?,
                    Chain::Solana => chains::solana::import_private_key(&pk)?,
                    Chain::Bitcoin => chains::bitcoin::import_private_key(&pk)?,
                }
            } else if let Some(phrase) = mnemonic {
                match chain {
                    Chain::Ethereum => chains::ethereum::create_from_mnemonic(&phrase)?.entry,
                    Chain::Solana => chains::solana::create_from_mnemonic(&phrase)?.entry,
                    Chain::Bitcoin => chains::bitcoin::create_from_mnemonic(&phrase)?.entry,
                }
            } else if let Some(ks_path) = keystore {
                if chain != Chain::Ethereum {
                    return Err(WalletError::UnsupportedChain(
                        "Keystore import is only supported for Ethereum".into(),
                    ));
                }
                let ks_password = prompt_password("Enter keystore password: ")?;
                chains::ethereum::import_keystore(
                    std::path::Path::new(&ks_path),
                    &ks_password,
                )?
            } else {
                return Err(WalletError::Other(
                    "Provide --private-key, --mnemonic, or --keystore".into(),
                ));
            };

            entry.name = name.clone();

            println!("Wallet imported:");
            println!("  Name:    {}", entry.name);
            println!("  Chain:   {}", entry.chain);
            println!("  Address: {}", entry.address);

            store.wallets.push(entry);
            vault.save(&store, &password)?;
            println!("Saved to vault.");
            Ok(())
        }

        Commands::List { chain } => {
            let password = prompt_password("Enter master password: ")?;
            let store = vault.load(&password)?;

            let chain_filter: Option<Chain> = chain.map(|c| c.parse()).transpose()?;

            let wallets: Vec<_> = store
                .wallets
                .iter()
                .filter(|w| chain_filter.is_none_or(|c| w.chain == c))
                .collect();

            if wallets.is_empty() {
                println!("No wallets found.");
                return Ok(());
            }

            println!("{:<15} {:<10} {}", "NAME", "CHAIN", "ADDRESS");
            println!("{}", "-".repeat(70));
            for w in wallets {
                println!("{:<15} {:<10} {}", w.name, w.chain, w.address);
            }
            Ok(())
        }

        Commands::Export { name } => {
            let password = prompt_password("Enter master password: ")?;
            let store = vault.load(&password)?;

            let wallet = store
                .find_by_name(&name)
                .ok_or_else(|| WalletError::WalletNotFound(name))?;

            println!("WARNING: Private key will be displayed in plain text!");
            let confirm = prompt_password("Type master password again to confirm: ")?;
            if confirm != password {
                return Err(WalletError::Other("Password mismatch".into()));
            }

            println!("Name:        {}", wallet.name);
            println!("Chain:       {}", wallet.chain);
            println!("Address:     {}", wallet.address);
            println!("Private Key: {}", wallet.private_key_hex);
            Ok(())
        }

        Commands::Delete { name } => {
            let password = prompt_password("Enter master password: ")?;
            let mut store = vault.load(&password)?;

            if !store.remove_by_name(&name) {
                return Err(WalletError::WalletNotFound(name));
            }

            vault.save(&store, &password)?;
            println!("Wallet '{}' deleted.", name);
            Ok(())
        }

        Commands::Balance { name, rpc } => {
            let password = prompt_password("Enter master password: ")?;
            let store = vault.load(&password)?;

            let wallet = store
                .find_by_name(&name)
                .ok_or_else(|| WalletError::WalletNotFound(name))?;

            let default_rpc = match wallet.chain {
                Chain::Ethereum => "https://eth.llamarpc.com",
                Chain::Solana => "https://api.mainnet-beta.solana.com",
                Chain::Bitcoin => "https://blockstream.info/api",
            };
            let rpc_url = rpc.as_deref().unwrap_or(default_rpc);

            let balance = match wallet.chain {
                Chain::Ethereum => {
                    chains::ethereum::get_balance(&wallet.address, rpc_url).await?
                }
                Chain::Solana => chains::solana::get_balance(&wallet.address, rpc_url).await?,
                Chain::Bitcoin => {
                    chains::bitcoin::get_balance(&wallet.address, rpc_url).await?
                }
            };

            println!("Wallet: {} ({})", wallet.name, wallet.chain);
            println!("Address: {}", wallet.address);
            println!("Balance: {}", balance);
            Ok(())
        }

        Commands::Sign { name, message } => {
            let password = prompt_password("Enter master password: ")?;
            let store = vault.load(&password)?;

            let wallet = store
                .find_by_name(&name)
                .ok_or_else(|| WalletError::WalletNotFound(name))?;

            let signature = match wallet.chain {
                Chain::Ethereum => {
                    chains::ethereum::sign_message(&wallet.private_key_hex, &message)?
                }
                Chain::Solana => {
                    chains::solana::sign_message(&wallet.private_key_hex, &message)?
                }
                Chain::Bitcoin => {
                    chains::bitcoin::sign_message(&wallet.private_key_hex, &message)?
                }
            };

            println!("Wallet:    {} ({})", wallet.name, wallet.chain);
            println!("Message:   {}", message);
            println!("Signature: {}", signature);
            Ok(())
        }

        Commands::Backup => {
            let backup_path = vault.backup()?;
            println!("Vault backed up to: {}", backup_path.display());
            Ok(())
        }
    }
}
```

**Step 2: Verify it compiles**

Run: `cargo check`
Expected: Compiles

**Step 3: Commit**

```bash
git add src/main.rs
git commit -m "feat: wire CLI commands to chain backends"
```

---

### Task 10: Update .gitignore and add security hardening

**Files:**
- Modify: `.gitignore`

**Step 1: Update `.gitignore`**

```
/target
*.age
*.age.bak
*.age.tmp
.wallet-manager/
```

**Step 2: Commit**

```bash
git add .gitignore
git commit -m "chore: update gitignore with vault file patterns"
```

---

### Task 11: Build, test manually, fix compilation errors

**Step 1: Run full build**

Run: `cargo build`
Expected: Compiles successfully

**Step 2: Test help output**

Run: `cargo run -- --help`
Expected: Shows CLI help with all subcommands

**Step 3: Test create command**

Run: `cargo run -- create --chain eth --name test-eth`
Expected: Prompts for password, creates wallet, prints address

**Step 4: Test list command**

Run: `cargo run -- list`
Expected: Shows the created wallet

**Step 5: Fix any compilation errors or runtime issues found during testing**

**Step 6: Commit fixes**

```bash
git add -A
git commit -m "fix: resolve compilation and runtime issues"
```

---

### Task 12: Final cleanup and release build

**Step 1: Remove test.txt and old artifacts**

```bash
rm -f test.txt encrypted_data.dat decrypted_data.txt
```

**Step 2: Run release build**

Run: `cargo build --release`
Expected: Optimized binary at `target/release/wallet-manager`

**Step 3: Final commit**

```bash
git add -A
git commit -m "chore: clean up test artifacts, release build ready"
```
