# Technical Architecture (SCF & Stellar Wave Aligned)

This document details IPIN's system architecture, Stellar & Soroban integration, on-chain vs. off-chain state boundaries, security model, and end-to-end payment data flows.

---

## 1. System Overview & Why Stellar Is Core

IPIN cannot operate as a purely Web2 database app without losing its core guarantee: **zero personal fronting**. Traditional apps like Splitwise only track off-chain IOUs, forcing one diner to pay the restaurant out-of-pocket and chase friends later.

IPIN replaces personal fronting with a **per-bill Stellar Escrow Vault**:
- **Sub-cent finality (~2.5–5s, $0.00001 fee):** Splitting a \$20–\$100 dinner bill across 6–10 people requires micro-payments where high EVM L1 gas fees destroy unit economics. Stellar makes micro-escrows financially viable.
- **Native Account Abstraction & Ramp Rails (`@pollar/core`):** Pollar bridges diners who only have local fiat rails (bank transfers/cards) and crypto-native diners (Freighter / Albedo) into the same Stellar vault.
- **Programmable Soroban Custody (`contracts/escrow`):** Moves escrow enforcement, target thresholds, and time-locked refunds into verifiable on-chain Rust WASM logic.

---

## 2. On-Chain vs. Off-Chain State Split

| Layer | Data / Logic | Storage / Runtime | Why It Lives Here |
|---|---|---|---|
| **Line-Item Claiming & Math** | Menu items, quantity steppers, proportional tax/tip penny balancing | Off-chain (Supabase PostgreSQL Realtime + Client) | High-frequency interactive UI updates (multiple diners tapping dishes simultaneously) require sub-100ms real-time sync without ledger bloat. |
| **Receipt Forensics (Verify AI)** | HTML5 Canvas Error Level Analysis (ELA) at 85% JPEG quantization | On-device (Client Browser) | Keeps sensitive bank screenshots private on the user's device with zero server compute cost. |
| **Escrow Vault & Settlement** | Vault creation, diner deposits, Stellar `Memo.text` traces, merchant release, time-locked refunds | On-chain (Stellar Horizon Testnet + Soroban WASM) | Cryptographic proof of pooled funds, transparent auditability via Stellar.Expert, and trustless settlement rules. |

---

## 3. Stellar & Soroban Integration Details

### A. Pollar Integration (`src/services/pollarStellar.ts`)
- **SDK Client:** `PollarClient` configured for `stellarNetwork: 'testnet'` with built-in `FreighterAdapter` and `AlbedoAdapter`.
- **External Wallet Signing:** Diners with browser extensions connect via `connectExternalStellarWallet('freighter' | 'albedo')`, sign Horizon XDRs client-side, and submit directly to Horizon Testnet.
- **Zero-Friction Diner Onboarding:** Diners without wallets pay via Pollar's multi-currency quote/ramp flow, settling into the vault on Stellar Testnet with a deterministic `Memo.text` (`IPIN-RAMP:<diner>`).
- **Human-Readable Error Mapping:** `mapStellarError()` translates raw Horizon result codes (`op_underfunded`, `op_no_destination`, `tx_bad_seq`) into actionable user messages.

### B. Soroban Smart Contract (`contracts/escrow/src/lib.rs`)
- **Live Stellar Testnet Contract ID:** `CDSU7RB2K5YH5KH4NYAANGW3H4PC3QQE3CSJRYLLGGPDRT2EMZRPN3ET`
- **Contract Explorer:** [Stellar.Expert Testnet Contract](https://stellar.expert/explorer/testnet/contract/CDSU7RB2K5YH5KH4NYAANGW3H4PC3QQE3CSJRYLLGGPDRT2EMZRPN3ET)
- **WASM Upload Tx:** `f4d5582f9c3c4f1b0dfd8234f4f932c178d79ddd7e14d7fb1cff579bda56e312`
- **Contract Deploy Tx:** `ac6a70c2b200e7f115bbb43caf3f08421bab8243d000e38dfa4d7334f32a7497`

The `IpinEscrowContract` manages trustless Stellar Asset Contract (SAC) token custody:
- `initialize(env, host, merchant, token, target_amount, deadline)`: Binds a vault to a SAC token (e.g., USDC), merchant address, target bill amount, and collection deadline. Extends instance TTL (`30 days` bump).
- `deposit(env, diner, amount)`: Transfers SAC tokens (`token::Client::transfer`) from the diner to the contract address, records persistent per-diner balance with TTL extension, and emits `("escrow", "deposit")`.
- `release_to_merchant(env)`: Enforces `total_collected >= target_amount` and `host.require_auth()`, marks `IsSettled = true` (checks-effects-interactions), transfers pooled tokens to `merchant`, and emits `("escrow", "released")`.
- `refund(env, diner)`: Allows diners to reclaim their exact deposit if `ledger.timestamp() > deadline` and the vault did not settle.

### C. State Archival Strategy (Soroban TTL)
- Instance metadata (`Host`, `Merchant`, `Token`, `TargetAmount`, `TotalCollected`, `Deadline`, `IsSettled`) is bumped to `30 * 17_280` ledgers (~30 days) on `initialize`, `deposit`, `release_to_merchant`, and `refund`.
- Per-diner deposit records (`DataKey::DinerDeposit(Address)`) live in **Persistent Storage** and extend TTL on each deposit so individual refund claims never expire prematurely.

---

## 4. End-to-End Payment Data Flow

```text
Host creates Bill Room & verifies restaurant bank (OPay/NUBAN)
  -> createRoomStellarVault() generates ed25519 vault & activates on Horizon Testnet via Friendbot
  -> Friends join link -> claim dishes (Supabase Realtime + Zero-Drift Penny Engine)
  -> Diner taps "Settle" -> PollarCheckoutModal quotes fiat-to-USDC conversion
     [Path A - Web3] FreighterAdapter/AlbedoAdapter signs Horizon payment XDR with Memo.text
     [Path B - Anchor] Pollar Testnet Anchor executes Horizon payment with Memo.text
  -> Transaction confirmed on Horizon (~2.5s) -> Receipt modal links to Stellar.Expert tx hash
  -> Target funded -> Host taps "Release Funds to Restaurant"
  -> PollarOffRampModal executes on-chain settlement with Memo.text("IPIN-PAY:...") & off-ramp receipt
```

---

## 5. Security Considerations

1. **Key Management (MVP vs. Phase 2):**
   - *Current Testnet MVP:* Ephemeral room vault keys are generated client-side via `Keypair.random()` and stored in browser `localStorage` for single-click Testnet host off-ramp testing.
   - *Phase 2 Soroban Production:* Eliminates client-held vault secrets entirely—the `IpinEscrowContract` itself holds SAC token custody, and `host.require_auth()` is authorized via **WebAuthn Passkeys / Freighter / Pollar Smart Accounts**.
2. **Checks-Effects-Interactions:** `release_to_merchant` and `refund` update storage state (`IsSettled = true` or `DinerDeposit = 0`) *before* invoking `token::Client::transfer`.
3. **Zero-Secrets Policy:** No production secret keys or signing seeds are ever committed to source control; `.env.example` contains only public client configuration.
4. **Client-Side Fraud Prevention:** Error Level Analysis (`src/utils/elaTamper.ts`) detects manipulated bank transfer screenshots before manual proof verification.

---

## 6. Infrastructure & Deployment

| Layer | Technology |
|---|---|
| Frontend | React 19, TypeScript, Tailwind CSS v4, Vite |
| Stellar & Onboarding | `@stellar/stellar-sdk` v17, `@pollar/core` v0.12 (`FreighterAdapter`, `AlbedoAdapter`) |
| Smart Contracts | Soroban SDK v22 (`contracts/escrow`, Rust WASM) |
| Realtime & Off-Chain State | Supabase PostgreSQL Realtime |
| Forensics & Auth | HTML5 Canvas ELA Engine, Native WebAuthn Hardware Passkeys |
| Hosting & CI | Firebase Hosting (`https://ipin.web.app`), GitHub Actions (`ci.yml`) |
