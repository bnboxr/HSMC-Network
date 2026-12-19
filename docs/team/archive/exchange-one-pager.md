# HSMC Network — Exchange Listing One-Pager

## 1. Project Name & Ticker
**HSMC Network** | Native: **HSMC** | Wrapped: **wHSMC** (BEP-20 / ERC-20)

## 2. Description
Privacy-first Layer 1 blockchain with cross-chain bridge, native fiat payment processor (HSMCPay via Stripe), and Monero-inspired cryptographic primitives (RingCT, stealth addresses, CLSAG ring signatures) — built in Rust.

## 3. Technology Highlights
- **Privacy stack** — RingCT, CLSAG ring signatures, stealth addresses (Rust node; web-wallet wiring in progress)
- **Cross-chain bridge** — M-of-N multisig to 10 chains via wHSMC, with fraud-proof challenge window
- **HSMCPay** — Native fiat on/off ramp via Stripe; fixed fees, transparent on-chain Treasury

## 4. Tokenomics
| Parameter | Value |
|-----------|-------|
| Max supply | 500,000,000 HSMC |
| Launch price | $0.045 |
| Block reward | 50 HSMC |
| Fee model | EIP-1559 dynamic (partial burn) |
| Treasury | 40% buyback & burn, 25% staking, 20% dev, 15% insurance |

## 5. Key Metrics
| Metric | Value |
|--------|-------|
| Consensus | Proof of Work (SHA-256d) |
| Block time | 60 seconds |
| Privacy | RingCT + stealth + CLSAG + Dandelion++ |
| Post-quantum | Roadmap: Kyber-1024 + Dilithium-5 |

## 6. Security
- Internal audit: 24 findings, all critical/high remediated
- OpenZeppelin v5 contracts
- AES-256-GCM encrypted seed storage
- Bug bounty funded via Treasury

## 7. Contact
- **Founder:** Ifrim George
- **GitHub:** https://github.com/bnboxr/HSMC-Network
