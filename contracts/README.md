# IPIN Soroban Smart Contracts

This directory contains the Soroban Rust smart contracts that power the Phase 2 decentralized escrow vaults on the Stellar network.

## Live Stellar Testnet Deployment

- **Contract ID:** `CDSU7RB2K5YH5KH4NYAANGW3H4PC3QQE3CSJRYLLGGPDRT2EMZRPN3ET`
- **Explorer:** [Stellar.Expert Testnet Contract](https://stellar.expert/explorer/testnet/contract/CDSU7RB2K5YH5KH4NYAANGW3H4PC3QQE3CSJRYLLGGPDRT2EMZRPN3ET)
- **WASM Upload Tx:** `f4d5582f9c3c4f1b0dfd8234f4f932c178d79ddd7e14d7fb1cff579bda56e312`
- **Contract Deploy Tx:** `ac6a70c2b200e7f115bbb43caf3f08421bab8243d000e38dfa4d7334f32a7497`
- **WASM SHA-256:** `d25dfbc9f6eeb1baff853ba1f8aae876ad6991ea46ba356448e5891ffb8e4edc`

Reproduce deployment to Testnet with Node + `@stellar/stellar-sdk`:
```bash
node scripts/deploy_soroban_testnet.mjs
```

---

## Architecture Overview

The `ipin-escrow` contract coordinates multi-party group bill pooling and direct merchant settlement without custodial intermediaries:

1. **`initialize`**: The host deploys an escrow vault for a dining bill room, configuring the merchant target amount and deadline.
2. **`deposit`**: Each dining participant authorizes and deposits their proportional share into the contract.
3. **`release_to_merchant`**: Once the target amount is pooled, the escrow releases funds directly to the verified restaurant address.
4. **`refund`**: If a bill room expires without reaching its target, participants can invoke time-locked refunds for their deposited balance.

---

## Local Development & Compilation

### Prerequisites
- [Rust toolchain](https://www.rust-lang.org/) (stable)
- `wasm32-unknown-unknown` compilation target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli):
  ```bash
  cargo install --locked stellar-cli --features opt
  ```

### Build Contract
Compile the escrow contract to WebAssembly:
```bash
cd contracts/escrow
cargo build --target wasm32-unknown-unknown --release
```

### Optimize Contract
Optimize the WASM binary for minimal gas execution on Stellar:
```bash
stellar contract optimize --wasm target/wasm32-unknown-unknown/release/ipin_escrow.wasm
```

### Run Unit Tests
```bash
cargo test
```
