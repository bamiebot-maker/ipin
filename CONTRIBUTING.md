# Contributing to IPIN

Thank you for your interest in contributing to IPIN! This document provides guidelines and instructions for developers working on the codebase, especially during Drips Wave sprints.

---

## 1. Quick Development Setup

### Prerequisites
- Node.js (v18 or higher)
- npm or pnpm

### Installation
```bash
# Clone the repository
git clone https://github.com/bamiebot-maker/ipin.git
cd ipin

# Install dependencies
npm install

# Start local Vite development server
npm run dev
```

### Environment Variables
Copy `.env.example` to `.env` and fill in your keys:
```bash
VITE_SUPABASE_URL=https://your-project.supabase.co
VITE_SUPABASE_ANON_KEY=your-anon-key
VITE_POLLAR_API_KEY=your-pollar-testnet-key
```

---

## 2. Testing & Quality Checks

Run unit tests locally before opening a pull request:
```bash
npm run test
```

Verify strict TypeScript build:
```bash
npm run build
```

Run the automated malware, secret, and supply-chain security check:
```bash
npm run security:check
```

---

## 3. Contribution Workflow for Drips Wave

1. **Find or Open an Issue:** Browse open issues tagged with `Stellar Wave`, `good first issue`, or `soroban`.
2. **Assign Task:** In the Drips Wave portal or on GitHub, request assignment to the issue before starting work.
3. **Branching:** Create a descriptive branch from `main`:
   - `feat/feature-name`
   - `fix/bug-description`
   - `docs/documentation-update`
4. **Linking Issues:** In your PR description, include `Closes #<issue_number>` or `Resolves #<issue_number>` so that the Wave tracking engine can link and award your contribution points.
5. **Code Review:** A maintainer will review your PR within 24–48 hours during sprint cycles.

---

## 4. Key Areas for Contribution

- **Soroban Contracts:** Porting testnet escrow logic to native Soroban WASM smart contracts.
- **Wallet Adapters:** Integrating Freighter (`@stellar/freighter-api`) and Albedo wallets.
- **Ramp Protocol (SEP-24/SEP-6):** Connecting additional international fiat anchor rails.
- **Client-Side Forensics:** Improving WebGL canvas acceleration for receipt image analysis.
