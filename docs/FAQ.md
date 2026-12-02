# Frequently Asked Questions (FAQ)

## 1. Do my friends need a crypto wallet or seed phrase to split a bill?
**No.** Friends open the shared room link in any mobile browser with zero app downloads or signups. They can settle via **Bank Transfer**, **Card**, or **Web3 (Freighter / Albedo)** through the Pollar payment gateway.

## 2. Why does IPIN use Stellar instead of a regular database?
Traditional bill splitters only record "IOUs", forcing one host to pay the restaurant out-of-pocket and chase friends later. IPIN deploys a cryptographic **Stellar Escrow Vault** for each bill so diners pool funds directly on-chain and settle straight to the restaurant's account—with sub-cent transaction fees (\$0.00001) and ~2.5-second finality.

## 3. What is the deployed Soroban smart contract for?
Our Phase 2 Rust contract [`IpinEscrowContract`](../contracts/escrow/src/lib.rs) (live on Stellar Testnet at [`CDSU7RB2K5YH5KH4NYAANGW3H4PC3QQE3CSJRYLLGGPDRT2EMZRPN3ET`](https://stellar.expert/explorer/testnet/contract/CDSU7RB2K5YH5KH4NYAANGW3H4PC3QQE3CSJRYLLGGPDRT2EMZRPN3ET)) enforces target funding thresholds and time-locked refunds trustlessly using Stellar Asset Contract (SAC) tokens.

## 4. How does "Verify AI" detect fake payment screenshots without leaking my data?
Verify AI runs **Error Level Analysis (ELA)** directly inside your browser via HTML5 Canvas (`src/utils/elaTamper.ts`). It recompresses the uploaded image at 85% JPEG quality and highlights pixel compression discrepancies in a visual heatmap. Your receipt never leaves your device.

## 5. How do I report a bug, security issue, or contribute during Drips Stellar Wave?
- **General bugs or feature ideas:** Open an issue using the templates in [`.github/ISSUE_TEMPLATE/`](../.github/ISSUE_TEMPLATE/).
- **Drips Wave tasks:** Look for open issues labeled `Stellar Wave` and follow [`CONTRIBUTING.md`](../CONTRIBUTING.md).
- **Security vulnerabilities:** Follow the private disclosure instructions in [`SECURITY.md`](../SECURITY.md).
