# Wallet Manager CLI — Design Document

## Overview

Terminal CLI tool for creating, importing, and managing cryptocurrency wallets across Ethereum, Solana, and Bitcoin. All wallets stored in a single `age`-encrypted vault file.

## Architecture

Trait-based multi-chain with unified vault. Each chain implements a `WalletBackend` trait. A single `Vault` struct manages the encrypted file. CLI delegates to the correct backend via `--chain` flag.

## Project Structure

```
src/
  main.rs          — CLI entry point (clap + tokio)
  cli.rs           — CLI argument definitions
  vault.rs         — Vault: load/save/encrypt/decrypt wallet store
  wallet.rs        — WalletEntry struct, WalletBackend trait
  chains/
    mod.rs
    ethereum.rs    — EVM wallet (alloy/k256)
    solana.rs      — Solana wallet (ed25519-dalek)
    bitcoin.rs     — Bitcoin wallet (bitcoin crate)
  error.rs         — Unified error type
```

## Data Model

```rust
struct WalletStore {
    version: u8,
    wallets: Vec<WalletEntry>,
}

struct WalletEntry {
    name: String,
    chain: Chain,
    address: String,
    private_key: String,       // hex-encoded
    created_at: String,        // ISO 8601
    imported: bool,
}

enum Chain { Ethereum, Solana, Bitcoin }
```

## CLI Commands

```
wallet-manager create --chain <eth|sol|btc> --name <label>
wallet-manager import --chain <eth|sol|btc> --name <label> --private-key <hex>
wallet-manager import --chain <eth|sol|btc> --name <label> --mnemonic <words>
wallet-manager import --chain eth --name <label> --keystore <path>
wallet-manager list [--chain <eth|sol|btc>]
wallet-manager export --name <label>
wallet-manager delete --name <label>
wallet-manager balance --name <label> [--rpc <url>]
wallet-manager sign --name <label> --message <msg>
wallet-manager backup
```

Password prompted interactively via `rpassword` (never CLI args).

## Encryption

Password-based `age` encryption (scrypt). Vault file at `~/.wallet-manager/vault.age`. Write operations: decrypt to memory, modify, re-encrypt atomically (write .tmp, rename).

## Dependencies

| Crate | Purpose |
|-------|---------|
| clap (derive) | CLI parsing |
| age | Password-based encryption |
| alloy | Ethereum keys, signing, RPC |
| ed25519-dalek | Solana keys and signing |
| bitcoin | Bitcoin keys, address derivation |
| bip39 | Mnemonic phrase support |
| serde / serde_json | Vault serialization |
| rpassword | Secure password input |
| dirs | Home directory resolution |
| tokio | Async runtime for RPC |
| zeroize | Zero sensitive memory on drop |

## Security

- Private keys only decrypted in memory, never on disk
- Password input via terminal (no echo, no CLI args, no env vars)
- Atomic file writes to prevent vault corruption
- `zeroize` on sensitive data when dropped
- Vault path in .gitignore
