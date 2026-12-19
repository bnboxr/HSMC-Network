# MEXC Listing Application — DRAFT

> ⚠️ **NOT SUBMISSION-READY.** Resolve all P0 blockers from listing-checklist.md first.

---

## Project Information

- **Project:** HSMC Network
- **Native Ticker:** HSMC
- **Wrapped Ticker:** wHSMC
- **Category:** Privacy-focused Layer 1 / Proof of Work
- **Website:** https://hsmc-network.ctonew.app (confirm before submission)
- **GitHub:** https://github.com/bnboxr/HSMC-Network
- **Explorer:** TBD — not yet deployed

---

## Executive Description

HSMC Network is a Rust-based Layer 1 blockchain project developing confidential transaction capabilities, native proof-of-work mining (SHA-256d), cross-chain wrapped assets (wHSMC on BSC/ETH/Polygon), and merchant payment utility via HSMCPay with Stripe integration.

**Current stage:** Pre-launch / active development. Private wallet flows, cryptographic proofs, bridge protections, and security findings are under active validation.

---

## Technical Status

| Component | Status |
|-----------|--------|
| **Consensus** | PoW — SHA-256d |
| **Privacy** | Rust primitives: RingCT, ring signatures (CLSAG), stealth addresses. Web wallet integration in progress. |
| **Wallet** | BIP39 25-word format, encrypted seed storage (AES-256-GCM) |
| **Bridge** | wHSMC contracts + relayer. Current: 2 chains. Roadmap: 10+. |
| **Smart Contracts** | No production VM/WASM runtime (removed from claims) |
| **HSMCPay** | Stripe integration (checkout, payout). Status: under active development. |
| **Security** | Internal audit completed (74 findings). Independent audit: pending. |

---

## Tokenomics

- **Maximum Supply:** 500,000,000 HSMC (fixed, immutable)
- **Circulating Supply:** 65,000,000 HSMC
- **Consensus:** Proof of Work (SHA-256d)
- **Treasury:** 40% buyback/burn, 25% staking rewards, 20% development, 15% insurance
- **Fee Model:** EIP-1559 dynamic fees + HSMCPay fixed fees ($1-$200)

---

## Listing Request

Request review for **HSMC/USDT** spot market after:
- Mainnet stabilization
- Deposit/withdrawal testing completion
- Supply + explorer data publication
- Security remediation
- Liquidity + market-making documentation
- Legal + KYC package completion

---

## Attachments (to prepare)
- Final whitepaper
- Technical specification
- Tokenomics + vesting table
- Independent security audit
- Legal opinion
- Team KYC package
- Explorer/API documentation
- Wallet integration guide
- Liquidity-lock proof
- Market-making plan
- Community metrics
- Privacy/compliance memorandum
- Incident-response contacts
