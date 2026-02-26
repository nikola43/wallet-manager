mod chains;
mod cli;
mod encryption;
mod error;
mod vault;
mod wallet;

use clap::Parser;
use cli::{Cli, Commands};
use error::{Result, WalletError};
use std::path::Path;
use vault::Vault;
use wallet::Chain;

fn prompt_password(prompt: &str) -> Result<String> {
    rpassword::prompt_password(prompt).map_err(|e| WalletError::Other(e.to_string()))
}

fn prompt_password_confirm() -> Result<String> {
    let p1 = prompt_password("Enter new vault password: ")?;
    let p2 = prompt_password("Confirm vault password: ")?;
    if p1 != p2 {
        return Err(WalletError::Other("Passwords do not match".into()));
    }
    Ok(p1)
}

/// Get PublicNode RPC URL for a given network name
fn get_rpc_url(chain: Chain, network: &str) -> Result<String> {
    match chain {
        Chain::Ethereum => match network.to_lowercase().as_str() {
            "ethereum" | "eth" => Ok("https://ethereum-rpc.publicnode.com".into()),
            "polygon" | "matic" => Ok("https://polygon-bor-rpc.publicnode.com".into()),
            "arbitrum" | "arb" => Ok("https://arbitrum-one-rpc.publicnode.com".into()),
            "optimism" | "op" => Ok("https://optimism-rpc.publicnode.com".into()),
            "base" => Ok("https://base-rpc.publicnode.com".into()),
            "bsc" | "bnb" => Ok("https://bsc-rpc.publicnode.com".into()),
            "avalanche" | "avax" => Ok("https://avalanche-c-chain-rpc.publicnode.com".into()),
            other => Err(WalletError::Other(format!(
                "Unknown EVM network '{}'. Supported: ethereum, polygon, arbitrum, optimism, base, bsc, avalanche",
                other
            ))),
        },
        Chain::Solana => Ok("https://solana-rpc.publicnode.com".into()),
        Chain::Bitcoin => Ok("https://blockstream.info/api".into()),
    }
}

async fn run(cli: Cli) -> Result<()> {
    let vault = Vault::new()?;
    println!("Vault: {}", vault.path().display());

    match cli.command {
        Commands::Create { chain, name } => {
            let chain: Chain = chain.parse()?;
            let password = if vault.exists() {
                prompt_password("Enter vault password: ")?
            } else {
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

            println!("Wallet created successfully!");
            println!("  Name:    {}", generated.entry.name);
            println!("  Chain:   {}", generated.entry.chain);
            println!("  Address: {}", generated.entry.address);
            if let Some(ref mnemonic) = generated.mnemonic {
                println!("  Mnemonic: {}", mnemonic);
                println!("  WARNING: Save your mnemonic phrase securely. It will not be shown again.");
            }

            store.wallets.push(generated.entry);
            vault.save(&store, &password)?;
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
                prompt_password("Enter vault password: ")?
            } else {
                prompt_password_confirm()?
            };
            let mut store = vault.load(&password)?;

            if store.find_by_name(&name).is_some() {
                return Err(WalletError::WalletAlreadyExists(name));
            }

            let mut entry = if let Some(ref pk) = private_key {
                match chain {
                    Chain::Ethereum => chains::ethereum::import_private_key(pk)?,
                    Chain::Solana => chains::solana::import_private_key(pk)?,
                    Chain::Bitcoin => chains::bitcoin::import_private_key(pk)?,
                }
            } else if let Some(ref phrase) = mnemonic {
                match chain {
                    Chain::Ethereum => chains::ethereum::create_from_mnemonic(phrase)?.entry,
                    Chain::Solana => chains::solana::create_from_mnemonic(phrase)?.entry,
                    Chain::Bitcoin => chains::bitcoin::create_from_mnemonic(phrase)?.entry,
                }
            } else if let Some(ref ks_path) = keystore {
                match chain {
                    Chain::Ethereum => {
                        let ks_password =
                            prompt_password("Enter keystore password: ")?;
                        chains::ethereum::import_keystore(Path::new(ks_path), &ks_password)?
                    }
                    _ => {
                        return Err(WalletError::Other(
                            "Keystore import is only supported for Ethereum".into(),
                        ));
                    }
                }
            } else {
                return Err(WalletError::Other(
                    "Provide --private-key, --mnemonic, or --keystore".into(),
                ));
            };

            entry.name = name.clone();
            entry.imported = true;

            println!("Wallet imported successfully!");
            println!("  Name:    {}", entry.name);
            println!("  Chain:   {}", entry.chain);
            println!("  Address: {}", entry.address);

            store.wallets.push(entry);
            vault.save(&store, &password)?;
        }

        Commands::List { chain } => {
            let password = prompt_password("Enter vault password: ")?;
            let store = vault.load(&password)?;

            let chain_filter: Option<Chain> = chain.map(|c| c.parse()).transpose()?;

            let wallets: Vec<_> = store
                .wallets
                .iter()
                .filter(|w| chain_filter.is_none_or(|c| w.chain == c))
                .collect();

            if wallets.is_empty() {
                println!("No wallets found.");
            } else {
                println!(
                    "{:<20} {:<12} {}",
                    "NAME", "CHAIN", "ADDRESS"
                );
                println!("{}", "-".repeat(72));
                for w in &wallets {
                    println!("{:<20} {:<12} {}", w.name, w.chain, w.address);
                }
            }
        }

        Commands::Export { name } => {
            let password = prompt_password("Enter vault password: ")?;
            let store = vault.load(&password)?;

            let entry = store
                .find_by_name(&name)
                .ok_or_else(|| WalletError::WalletNotFound(name.clone()))?;

            // Confirm before showing the private key
            let _ = prompt_password("Confirm password to export private key: ")?;

            println!("Private key for '{}':", name);
            println!("{}", entry.private_key_hex);
        }

        Commands::Delete { name } => {
            let password = prompt_password("Enter vault password: ")?;
            let mut store = vault.load(&password)?;

            if !store.remove_by_name(&name) {
                return Err(WalletError::WalletNotFound(name));
            }

            vault.save(&store, &password)?;
            println!("Wallet '{}' deleted.", name);
        }

        Commands::Balance { name, network, rpc } => {
            let password = prompt_password("Enter vault password: ")?;
            let store = vault.load(&password)?;

            let entry = store
                .find_by_name(&name)
                .ok_or_else(|| WalletError::WalletNotFound(name.clone()))?;

            let rpc_url = match rpc {
                Some(url) => url,
                None => get_rpc_url(entry.chain, &network)?,
            };

            println!("Network: {} ({})", network, rpc_url);

            let balance = match entry.chain {
                Chain::Ethereum => {
                    chains::ethereum::get_balance(&entry.address, &rpc_url).await?
                }
                Chain::Solana => {
                    chains::solana::get_balance(&entry.address, &rpc_url).await?
                }
                Chain::Bitcoin => {
                    chains::bitcoin::get_balance(&entry.address, &rpc_url).await?
                }
            };

            println!("Balance for '{}' ({}):", name, entry.address);
            println!("  {}", balance);
        }

        Commands::Sign { name, message } => {
            let password = prompt_password("Enter vault password: ")?;
            let store = vault.load(&password)?;

            let entry = store
                .find_by_name(&name)
                .ok_or_else(|| WalletError::WalletNotFound(name.clone()))?;

            let signature = match entry.chain {
                Chain::Ethereum => {
                    chains::ethereum::sign_message(&entry.private_key_hex, &message)?
                }
                Chain::Solana => {
                    chains::solana::sign_message(&entry.private_key_hex, &message)?
                }
                Chain::Bitcoin => {
                    chains::bitcoin::sign_message(&entry.private_key_hex, &message)?
                }
            };

            println!("Signature for '{}' on '{}':", name, message);
            println!("{}", signature);
        }

        Commands::Backup => {
            let path = vault.backup()?;
            println!("Vault backed up to: {}", path.display());
        }
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli).await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
