# HSMC Network — Due Diligence Package

> ⚠️ **DRAFT — NOT FOR SUBMISSION.** Contains identified gaps that must be resolved.

---

## 1. Technology

### Architecture
```
HSMC Node (Rust)
├── hsmc-core — Chain state, blocks, mempool, governance
├── hsmc-crypto — RingCT, ring sigs, stealth, Kyber, Dilithium
├── hsmc-p2p — libp2p gossip, Dandelion++, discovery
├── hsmc-rpc — JSON-RPC server
├── hsmc-storage — RocksDB: blocks, txs, UTXO, state
├── hsmc-stratum — Mining pool protocol (V1 wired, V2 partial)
├── hsmc-vm — WASM runtime (NOT YET IMPLEMENTED)
├── hsmc-pos — Staking module (NOT YET IMPLEMENTED)
└── hsmc-starks — zk-STARK proofs (NOT YET IMPLEMENTED)

API Server (Bun, port 3001)
├── 44 SQLite tables, Supabase-compatible REST
├── Stripe checkout/payout/webhook
├── AES-256-GCM column encryption
└── Rate limiting (100 req/min)

Frontend (React/Vite, port 3000)
├── 46 components + 20 pages
├── BIP39 wallet (25-word HSMC format)
├── Staking, Mining, Governance, DEX UIs
└── Dark theme (fintech)
```

### Component Status

| Component | Status | Notes |
|-----------|--------|-------|
| Rust node | ✅ | Core, crypto, P2P, RPC, storage |
| PoW (SHA-256d) | ✅ | Standardized algorithm |
| RingCT | 🔧 | Rust-level, not wired to UI |
| Ring Signatures (CLSAG) | ✅ | Rust-level |
| Stealth Addresses | ✅ | Rust-level |
| Post-Quantum Crypto | 🔧 | Kyber/Dilithium primitives, not integrated |
| Stratum V2 | 🔧 | Noise IK implemented, V1 still primary |
| VM/WASM | ❌ | Not implemented — do not claim |
| Bridge (2 chains) | 🔧 | Contracts + relayer, fraud-proof pending |
| WebAuthn | 🔧 | Registration works, 2FA flow incomplete |
| Smart Contracts | 🔧 | wHSMC + BridgeMinter (not deployed to mainnet) |

### Limitations (must disclose)
- End-to-end private transactions not yet available in web wallet
- RingCT proofs are not production-grade Bulletproofs
- Bridge is 2-chain, multisig relayer (not trustless)
- No independent security audit completed
- No VM/WASM smart contract runtime
- PoS/staking module not implemented (staking UI uses DB-based simulation)

---

## 2. Team

**Primary:** Ifrim George / OXR.org

### Required (not yet prepared):
- Legal entity registration
- Founder biographies and identities
- Jurisdiction and corporate structure
- Prior work and track record
- Beneficial owner chart
- KYC documents
- Conflict disclosures
- Contact and escalation details

---

## 3. Tokenomics

### Approved Supply Model
- **Maximum Supply:** 500,000,000 HSMC (fixed, immutable)
- **Circulating Supply:** 65,000,000 HSMC
- **Consensus:** Proof of Work (SHA-256d)

### Allocation
| Category | Percentage | Tokens |
|----------|------------|--------|
| Mining Rewards | 40% | 200,000,000 |
| Ecosystem/Treasury | 25% | 125,000,000 |
| Team & Advisors | 10% | 50,000,000 |
| Staking Rewards | 15% | 75,000,000 |
| Liquidity/Marketing | 10% | 50,000,000 |

### Economics
- **EIP-1559 Fee Burn:** Partial transaction fee burn → deflationary
- **Treasury Buyback & Burn:** 40% of HSMCPay fees → constant buy pressure
- **Staking:** Genesis 12.5% APR, Beta 18% APR
- **HSMCPay Fixed Fees:** $1 (< $6K), $3 ($6-10K), $5 ($10-50K), $10 ($50K-1M), $200 (> $1M)

### Required (not yet published):
- Vesting contracts and wallet addresses
- Unlock schedule
- Treasury wallet addresses
- Wrapped token reserve reconciliation

---

## 4. Security

### Internal Audit Results
- **Date:** 2026-07-21
- **Total Findings:** 74
- **Critical:** 9 | **High:** 7 | **Medium:** 31 | **Low:** 27

### Critical Findings (all require remediation)
| ID | Finding | Status |
|----|---------|--------|
| C1 | 30 Rust files with unwrap() | ✅ Fixed (102 occurrences) |
| C2 | Privacy features not connected in UI | 🔧 In progress |
| C3 | .env credentials in repo | ✅ Fixed |
| C4 | local-db mock claim | ✅ Verified real |
| C5-C8 | TypeScript `as any` patterns | ✅ Fixed |
| — | Seed backup compromise | 🔴 Pending |
| — | Authentication bypass in privileged functions | 🔴 Pending |
| — | Wallet password exposure | 🔴 Pending |
| — | HSMCPay idempotency issues | 🔴 Pending |
| — | Unauthenticated treasury operations | 🔴 Pending |

### Required
- **Independent cryptographic audit:** NOT YET COMPLETED
- **Smart contract audit:** NOT YET COMPLETED
- **Penetration test:** NOT YET COMPLETED
- **Bug bounty program:** NOT YET ESTABLISHED

### Remediation Matrix (template)
| Finding | Component | Fix Commit | Independent Retest | Residual Risk | Date | Owner |
|---------|-----------|------------|-------------------|---------------|------|-------|
| [to be completed for each finding] |

---

## 5. Legal & Compliance

### Required (not yet prepared)
- Legal entity registration
- Jurisdiction of incorporation
- Legal opinion on token classification
- Securities law analysis
- AML/KYC policy
- Sanctions screening policy
- Privacy feature risk memorandum
- Terms of Service
- Privacy Policy
- Data protection compliance
- Incident response plan
- Regulatory contact

---

## 6. Exchange Readiness

### Self-Assessment
- **Overall Score:** 35/100
- **P0 Blockers:** 12 unresolved
- **Recommendation:** DO NOT SUBMIT until P0 blockers resolved

See `listing-checklist.md` for complete gap analysis.
