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
