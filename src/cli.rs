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
        #[arg(short, long)]
        chain: String,
        #[arg(short, long)]
        name: String,
    },
    /// Import an existing wallet
    Import {
        #[arg(short, long)]
        chain: String,
        #[arg(short, long)]
        name: String,
        #[arg(long, group = "import_source")]
        private_key: Option<String>,
        #[arg(long, group = "import_source")]
        mnemonic: Option<String>,
        #[arg(long, group = "import_source")]
        keystore: Option<String>,
    },
    /// List all wallets
    List {
        #[arg(short, long)]
        chain: Option<String>,
    },
    /// Export wallet private key
    Export {
        #[arg(short, long)]
        name: String,
    },
    /// Delete a wallet
    Delete {
        #[arg(short, long)]
        name: String,
    },
    /// Check wallet balance
    Balance {
        #[arg(short, long)]
        name: String,
        /// Network for EVM chains: ethereum, polygon, arbitrum, optimism, base, bsc, avalanche
        #[arg(long, default_value = "ethereum")]
        network: String,
        /// Custom RPC URL (overrides --network)
        #[arg(long)]
        rpc: Option<String>,
    },
    /// Sign a message
    Sign {
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        message: String,
    },
    /// Backup the vault file
    Backup,
}
