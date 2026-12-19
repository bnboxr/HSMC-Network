# HSMC Network — Pitch Deck Outline (10 Slides)

> ⚠️ All claims must match current implementation. Label roadmap vs. implemented.

---

## Slide 1: Title & Disclosure
- **HSMC Network** — Privacy-First Layer 1 Blockchain
- Ticker: HSMC | wHSMC
- Stage: "Technology under active validation"
- Contact: [to be added]

---

## Slide 2: The Problem
- Public-chain financial data exposure: every transaction visible forever
- Fragmented payment rails: crypto holders must use centralized exchanges
- Privacy coins lack fiat on/off ramps and cross-chain utility
- Post-quantum threat to existing elliptic-curve cryptography

---

## Slide 3: The Solution
- Privacy-first L1 with RingCT, stealth addresses, ring signatures
- Native fiat ramp via HSMCPay + Stripe (fixed fees, not percentage)
- Cross-chain wrapped token (wHSMC) on BSC, ETH, Polygon
- Post-quantum crypto roadmap: Kyber-1024, Dilithium-5
- **Accurately distinguish implemented vs. roadmap features**

---

## Slide 4: Technology
- **Node:** Rust — hsmc-core, hsmc-crypto, hsmc-p2p, hsmc-rpc
- **Consensus:** Proof of Work (SHA-256d)
- **Wallet:** BIP39 25-word, AES-256-GCM encrypted seed
- **API:** Bun HTTP server, 44 SQLite tables, Supabase-compatible REST
- **Frontend:** React + Vite + Tailwind dark theme
- **Include trust boundaries and limitations**

---

## Slide 5: Privacy Model
| Feature | Status |
|---------|--------|
| RingCT | Rust-level ✅ — UI wiring 🔧 |
| Ring Signatures (CLSAG) | Rust-level ✅ |
| Stealth Addresses | Rust-level ✅ |
| Post-Quantum (Kyber/Dilithium) | Rust primitives 🔧 |
| Shielded Pool (zk-STARK) | Roadmap ⏳ |

- **Limitations:** End-to-end private transactions not yet available in web wallet
- **Audit plan:** Independent cryptographic audit pending

---

## Slide 6: Cross-Chain & Payments
- **wHSMC:** Wrapped token on BSC/ETH/Polygon (deployment pending)
- **Bridge:** Dual-mode (classic + post-quantum), 2 chains active
- **HSMCPay:** Fiat on/off ramp via Stripe
  - Fixed fees: $1 (< $6K) to $200 (> $1M)
  - Treasury: 40% buyback/burn, 25% staking, 20% dev, 15% insurance

---

## Slide 7: Tokenomics
- **Max Supply:** 500,000,000 HSMC (fixed)
- **Circulating:** 65,000,000 HSMC
- **Allocation:** [To be detailed with wallet addresses]
- **Deflationary:** EIP-1559 fee burn + Treasury buyback/burn
- **Staking:** Genesis 12.5% APR, Beta 18% APR
- **Vesting:** Team 10% with vesting schedule

---

## Slide 8: Market & Competitors
| Project | Privacy | Fiat Ramp | Cross-Chain | Post-Quantum |
|---------|---------|-----------|-------------|--------------|
| Monero | RingCT | ❌ | ❌ | ❌ |
| Zcash | zk-SNARKs | ❌ | ❌ | ❌ |
| Firo | Lelantus | ❌ | ❌ | ❌ |
| **HSMC** | RingCT | ✅ HSMCPay | ✅ wHSMC | 🔧 Roadmap |

- **Positioning:** "Privacy L1 with real payment utility" — not "Monero killer"

---

## Slide 9: Security, Compliance & Roadmap
- **Internal Audit:** 74 findings, remediation in progress
- **Independent Audit:** Pending
- **Legal:** Entity registration + legal opinion pending
- **Exchange Readiness:** P0 blockers documented, active remediation
- **Roadmap:** Mainnet → Explorer → wHSMC deploy → CEX listing → Post-quantum

---

## Slide 10: Traction & Listing Plan
- **Testnet:** Active development, frontend + API live
- **Community:** [To be built — X, Telegram, Discord, Reddit]
- **Liquidity Plan:** DEX pools → CEX listing → Treasury buyback
- **Contact:** [To be added]
- **Ask:** Exchange listing consideration for HSMC/USDT
