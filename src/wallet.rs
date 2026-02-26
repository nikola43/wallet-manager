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
    #[zeroize(skip)]
    pub chain: Chain,
    pub address: String,
    pub private_key_hex: String,
    pub created_at: String,
    #[zeroize(skip)]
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
