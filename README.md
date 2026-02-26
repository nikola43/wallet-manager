<p align="center">
  <h1 align="center">wallet-manager</h1>
  <p align="center">
    <strong>Multi-chain cryptocurrency wallet manager for the terminal</strong>
  </p>
  <p align="center">
    <a href="#features">Features</a> &bull;
    <a href="#installation">Installation</a> &bull;
    <a href="#usage">Usage</a> &bull;
    <a href="#supported-chains">Chains</a> &bull;
    <a href="#security">Security</a>
  </p>
</p>

---

A fast, offline-first CLI tool to **create**, **import**, and **manage** cryptocurrency wallets across Ethereum, Solana, and Bitcoin. All private keys are stored in a single encrypted vault using [age](https://age-encryption.org/) (scrypt) encryption. No accounts, no cloud, no tracking.

## Features

- **Multi-chain** — Ethereum (+ all EVM chains), Solana, Bitcoin (native segwit)
- **Create wallets** — Generate new wallets with cryptographically secure randomness
- **Import wallets** — From private key, mnemonic phrase (BIP-39), or Ethereum keystore JSON
- **Encrypted vault** — All keys stored in a single `age`-encrypted file with scrypt KDF
- **Check balances** — Query on-chain balances via free [PublicNode](https://publicnode.com) RPCs
- **Sign messages** — EIP-191 (Ethereum), Ed25519 (Solana), Bitcoin signed message format
- **Cross-platform** — Works on macOS, Linux, and Windows
- **Offline-first** — Keys never leave your machine; network only used for balance/RPC queries

## Installation

### From source

```bash
# Requires Rust 1.85+ (nightly recommended)
git clone https://github.com/nikola43/wallet-manager.git
cd wallet-manager
cargo build --release

# Binary at target/release/wallet-manager
# Optionally copy to PATH:
cp target/release/wallet-manager /usr/local/bin/
```

## Usage

### Create a wallet

```bash
# Ethereum
wallet-manager create --chain eth --name my-eth

# Solana
wallet-manager create --chain sol --name my-sol

# Bitcoin (native segwit / P2WPKH)
wallet-manager create --chain btc --name my-btc
```

### Import a wallet

```bash
# From private key
wallet-manager import --chain eth --name imported --private-key 0xac09...

# From mnemonic phrase (BIP-39)
wallet-manager import --chain sol --name from-seed --mnemonic "word1 word2 ... word12"

# From Ethereum keystore JSON
wallet-manager import --chain eth --name from-ks --keystore ./keystore.json
```

### List wallets

```bash
wallet-manager list
wallet-manager list --chain eth    # filter by chain
```

```
NAME                 CHAIN        ADDRESS
------------------------------------------------------------------------
my-eth               ethereum     0x742d35Cc6634C0532925a3b844Bc9e7595f2bD18
my-sol               solana       7EcDhSYGxXyscszYEp35KHN8vvw3svAuLKTzXwCFLtV
my-btc               bitcoin      bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4
```

### Check balance

```bash
# Ethereum mainnet (default)
wallet-manager balance --name my-eth

# Other EVM networks
wallet-manager balance --name my-eth --network polygon
wallet-manager balance --name my-eth --network arbitrum
wallet-manager balance --name my-eth --network optimism
wallet-manager balance --name my-eth --network base
wallet-manager balance --name my-eth --network bsc
wallet-manager balance --name my-eth --network avalanche

# Solana / Bitcoin (auto-detected from chain)
wallet-manager balance --name my-sol
wallet-manager balance --name my-btc

# Custom RPC
wallet-manager balance --name my-eth --rpc https://my-rpc.example.com
```

### Sign a message

```bash
wallet-manager sign --name my-eth --message "hello world"
```

### Export private key

```bash
wallet-manager export --name my-eth    # requires password confirmation
```

### Delete a wallet

```bash
wallet-manager delete --name my-eth
```

### Backup vault

```bash
wallet-manager backup    # creates timestamped copy
```

## Supported Chains

| Chain | Key Type | Address Format | BIP Path |
|-------|----------|---------------|----------|
| Ethereum / EVM | secp256k1 | 0x-prefixed checksummed | m/44'/60'/0'/0/0 |
| Solana | Ed25519 | Base58 | First 32 bytes of seed |
| Bitcoin | secp256k1 | Bech32 (bc1...) P2WPKH | m/84'/0'/0'/0/0 |

### Supported EVM Networks (via PublicNode)

| Network | Flag |
|---------|------|
| Ethereum | `--network ethereum` (default) |
| Polygon | `--network polygon` |
| Arbitrum One | `--network arbitrum` |
| Optimism | `--network optimism` |
| Base | `--network base` |
| BNB Smart Chain | `--network bsc` |
| Avalanche C-Chain | `--network avalanche` |

## Security

| Layer | Implementation |
|-------|---------------|
| Encryption | [age](https://age-encryption.org/) with scrypt passphrase KDF |
| Key storage | Single encrypted file at `~/.wallet-manager/vault.age` |
| Password input | Via TTY (`rpassword`) — no echo, no CLI args, no env vars |
| File permissions | `600` on vault files, `700` on directory (Unix) |
| Atomic writes | Write to `.tmp` then `rename` — prevents vault corruption |
| Memory safety | `zeroize` on sensitive structs (keys zeroed on drop) |

**The vault file is the only thing you need to back up.** It contains all wallets encrypted with your master password.

### What this tool does NOT do

- Does not connect to any cloud service
- Does not phone home or collect telemetry
- Does not store your password anywhere
- Does not require an account or API key

## Vault Location

| OS | Path |
|----|------|
| macOS | `~/.wallet-manager/vault.age` |
| Linux | `~/.wallet-manager/vault.age` |
| Windows | `C:\Users\<you>\.wallet-manager\vault.age` |

## Tech Stack

- **Rust** — Fast, memory-safe, single binary
- **[alloy](https://alloy.rs)** — Ethereum wallet operations and RPC
- **[ed25519-dalek](https://docs.rs/ed25519-dalek)** — Solana Ed25519 cryptography
- **[rust-bitcoin](https://docs.rs/bitcoin)** — Bitcoin key management and signing
- **[age](https://age-encryption.org)** — Modern file encryption
- **[clap](https://clap.rs)** — CLI argument parsing

## License

MIT
