# HSMC Exchange Listing — Checklist

> **NOT SUBMIT-READY.** This document tracks gaps between claims and reality.
> Updated 2026-08-01.

---

## P0 BLOCKERS — Must fix before any exchange application

| # | Blocker | Status | Fix |
|---|---------|--------|-----|
| 1 | **Supply conflict**: some docs say 1T, others say 500M | 🔴 | Standardize ALL docs to 500M HSMC |
| 2 | **Privacy overclaim**: RingCT exists in Rust but not wired to web wallet | 🔴 | Clearly label as "Rust-level, UI pending" |
| 3 | **RingCT proofs are stubs**, not production Bulletproofs | 🔴 | Implement real Bulletproofs or downgrade claim |
| 4 | **Security audit**: 9 critical + 7 high findings unresolved | 🔴 | Remediate all critical/high findings |
| 5 | **No independent audit** completed | 🔴 | Commission external audit |
| 6 | **wHSMC contracts** not deployed/verified on mainnet | 🔴 | Deploy + verify on BSC/ETH testnet first |
| 7 | **No public explorer** with real data | 🔴 | Deploy explorer with supply/block APIs |
| 8 | **No liquidity or market data** exists | 🔴 | Create DEX pools, get price discovery |
| 9 | **No legal entity** or team KYC prepared | 🔴 | Register entity, prepare KYC docs |
| 10 | **No official social channels** established | 🔴 | Create X, Telegram, Discord, Reddit |
| 11 | **HSMCPay Stripe status** unclear | 🔴 | Verify and document live Stripe integration |
| 12 | **Inconsistent PoW algorithm** in docs | 🔴 | Standardize: SHA-256d (current impl) |

## P1 — Before mainnet announcement

| # | Item | Status |
|---|------|--------|
| 13 | Stratum V2 claim: V1 is wired, V2 incomplete | 🔴 Downgrade or finish V2 |
| 14 | VM/WASM claim: no runtime exists | 🔴 Remove claim entirely |
| 15 | Bridge scope: 2 chains, not 10+ as claimed | 🔴 Document actual scope |
| 16 | Bridge fraud-proof not implemented | 🔴 Implement or note as roadmap |
| 17 | WebAuthn not in production 2FA flow | 🟡 Document current state |
| 18 | Seed backup compromise vulnerability | 🔴 Fix critical finding |
| 19 | Authentication bypass in privileged functions | 🔴 Fix critical finding |
| 20 | Vesting wallets and unlock schedule not published | 🟡 Publish on-chain |

## Have / Ready

| Item | Status |
|------|--------|
| Rust node with PoW (SHA-256d) | ✅ |
| BIP39 wallet (25-word HSMC format) | ✅ |
| Encrypted seed storage | ✅ |
| Privacy primitives in Rust (RingCT, stealth, ring sigs) | ✅ |
| Bridge contracts + relayer (2 chains) | ✅ |
| HSMCPay fee schedule + Treasury model | ✅ |
| Internal security audit (74 findings) | ✅ |
| API server with 44 tables | ✅ |
| Frontend (46 components, 20 pages) | ✅ |
| Android native project | ✅ |
| Blueprint documentation | ✅ |
| Business plan (revision 4) | ✅ |

---

## Application Readiness Score: 35/100

**Verdict:** DO NOT submit to any exchange until P0 blockers are resolved.
