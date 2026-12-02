# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 1.0.x   | :white_check_mark: |

## Reporting a Vulnerability

The IPIN project takes security seriously, especially regarding cryptographic key management and on-chain escrow operations.

If you discover a security vulnerability within IPIN:
1. **Do not** disclose the vulnerability publicly in issues or pull requests.
2. Email details and steps to reproduce directly to the project maintainers via GitHub security advisories or via private maintainer contact.
3. We will acknowledge receipt within 48 hours and work with you to patch and verify the fix.

## Key Hygiene & Non-Custodial Principles

- IPIN client vaults generate keys on the client device. 
- Private keys must never be logged, committed to source code, or transmitted to any third-party analytics.

## Automated PR Malware & Supply-Chain Scanning

Every pull request is gated by `.github/workflows/security.yml` and `npm run security:check`:
- **Static Malware & Drainer Scanner (`scripts/pr_security_scan.mjs`):** Blocks dynamic code execution (`eval`, `new Function`), hex/unicode obfuscation, unexpected binary executables, hardcoded secrets (`S...` Stellar seeds, tokens), `unsafe` Rust blocks in Soroban contracts, malicious `package.json` lifecycle hooks, and unauthorized outbound URLs in `src/`.
- **Supply-Chain Isolation:** Installs dependencies with `npm ci --ignore-scripts` and audits via `npm audit --audit-level=high` plus GitHub Dependency Review.
- **CodeQL SAST:** Scans JavaScript/TypeScript code paths for injection, XSS, and unsafe dataflows.
