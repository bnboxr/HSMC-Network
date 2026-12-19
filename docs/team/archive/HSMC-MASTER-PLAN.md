# HSMC NETWORK — MASTER PLAN
**Data: 2026-07-23 | 416 sub-task-uri | 1,896 ore | 34 feature-uri**

---

## PARTEA 1: STATUS CURENT

### ✅ COMPLET (funcțional)

| # | Componentă | Detalii |
|---|-----------|---------|
| 1 | **Rust Node** | 8 crate-uri, ~15,000 linii, 30+ endpoint-uri RPC (health, block, tx, mining, crypto) |
| 2 | **Crypto primitives Monero-grade** | RingCT, CLSAG ring signatures, stealth addresses — accesibile via RPC API |
| 3 | **EVM Smart Contracts** | WHSMC.sol (ERC-20 wrapped), BridgeMinter.sol cu fraud proofs (propose/challenge/slash) |
| 4 | **Bridge 10 chain connectors** | BTC, ETH, BSC, Solana, Polygon, Avalanche, Arbitrum, Optimism, Base, Cosmos |
| 5 | **Frontend React** | 30+ componente, zero mock-uri, TanStack Start + Vite + Tailwind |
| 6 | **API Server** | 1,308 linii TypeScript, port 3001, JWT + TLS + API key auth |
| 7 | **AI Swarm (Co-Pilot)** | 7 agenți: foreman, concierge, bridge, auditor, sentinel, watcher, redteam |
| 8 | **Mining Server** | 900+ linii, port 3333, PoW SHA-256d, Stratum V1 |
| 9 | **P2P Networking** | Noise IK encryption pentru comunicare între noduri |
| 10 | **API Auth** | JWT + TLS + API key, rate limiting |
| 11 | **Attack Surface Map** | Documentat complet în `attack-surface-map.md` |
| 12 | **HSMCPay UI** | Buy/Sell flow complet în frontend |
| 13 | **Treasury** | GET /treasury/balance + /treasury/transactions, fee tracking |
| 14 | **Token Metrics** | /rest/v1/token_metrics endpoint în api-server |
| 15 | **Privacy Utils** | `privacy-utils.ts` — 100% crypto real, fără stub-uri |

### 🟡 PARȚIAL (necesită muncă)

| # | Componentă | Status | Detalii |
|---|-----------|--------|---------|
| 1 | **Privacy în web wallet** | 50% | `privacy-utils.ts` există dar nu e importat/wired în WalletSection.tsx; toate tranzacțiile web sunt transparente |
| 2 | **HSMCPay settlement** | 55% | UI complet, dar settlement-ul folosește DB local, nu Stripe real (PaymentIntent real e parțial) |
| 3 | **Stratum V2** | 60% | Implementat Stratum V1 cu TODO "upgrade to V2"; fără Noise encryption pentru mining |
| 4 | **Rust error handling** | 85% | 25 fișiere Rust încă folosesc `unwrap()` — vor cauza panic crash în producție |
| 5 | **WebAuthn biometric** | 40% | Implementat în api-server dar neconectat la frontend; doar TOTP disponibil |
| 6 | **Bridge deployment** | 30% | 10 connectors scrise, doar 3 deployabile (BTC, ETH, BSC) |
| 7 | **RingCT Bulletproofs** | 70% | Există în Rust dar hash-based stub; nu folosește Dalek Bulletproofs reale |
| 8 | **PoW Algorithm** | 50% | SHA-256d implementat; whitepaper-ul pretinde "RandomX-like" — enum pregătit dar RandomX neimplementat |
| 9 | **Decoy selection** | 60% | Folosește PRNG non-criptografic — slăbește privacy |
| 10 | **Governance** | 50% | Vot există dar fără timelock, fără auto-enforcement on-chain |
| 11 | **Staking** | 40% | DB-based, nu on-chain consensus |

### ❌ LIPSĂ (zero cod)

| # | Componentă | Detalii |
|---|-----------|---------|
| 1 | **Post-quantum crypto** | Kyber-1024, Dilithium-5, SPHINCS+ — nimic implementat |
| 2 | **zk-STARKs + Shielded pools** | Zero-knowledge pools private |
| 3 | **Smart Contract VM/WASM** | Niciun runtime de smart contracts |
| 4 | **Stablecoins native** | USDHSMC, EURHSMC, XAUHSMC |
| 5 | **Card issuance / EMV / PCI-DSS** | Carduri fizice și virtuale |
| 6 | **Telegram Bot** | Bot pentru plăți și notificări |
| 7 | **WhatsApp Gateway** | Gateway pentru plăți via WhatsApp |
| 8 | **QR payments** | Plăți prin coduri QR |
| 9 | **Wallet Purifier Mode** | Anti-Pegasus, TEE/mini-OS |
| 10 | **L2 Rollups** | Layer 2 scaling |
| 11 | **State Channels** | Canale de plată off-chain |
| 12 | **Sharding** | Partitionare blockchain |
| 13 | **Oracle multi-source** | Price feed-uri din multiple surse |
| 14 | **Concentrated liquidity AMM** | AMM cu liquidity concentrat (UniV3-style) |
| 15 | **Formal verification** | Verificare formală a contractelor |
| 16 | **HSM/SE** | Hardware Security Module / Secure Enclave |
| 17 | **IDS/IPS** | Intrusion Detection/Prevention System |
| 18 | **Bug bounty program** | Program de recompense pentru bug-uri |
| 19 | **Deanonymization engine** | Motor de analiză a confidențialității |
| 20 | **KYC gates** | Porți KYC optionale pentru compliance |
| 21 | **SOC (Security Operations Center)** | Monitorizare 24/7 |
| 22 | **Mobile wallet** | Aplicație iOS/Android |
| 23 | **Desktop wallet** | Aplicație desktop (Electron/Tauri) |
| 24 | **Hardware wallet** | Integrare Ledger/Trezor |
| 25 | **Integration tests** | Zero teste de integrare existente |
| 26 | **PoS consensus** | Totul e pur PoW; zero cod pentru Proof of Stake |
| 27 | **WASM runtime** | Zero cod pentru WASM execution |
| 28 | **Hybrid PoW+PoS** | Whitepaper-ul pretinde hybrid — nu există |

### 🔴 DISCREPANȚE WHITEPAPER vs COD

| # | Whitepaper | Cod real | Severitate |
|---|------------|----------|------------|
| 1 | **500M HSMC supply** | **1 TRILLION (1,000,000,000,000)** | 🔴 CRITICAL |
| 2 | **Stratum V2** | V1 cu TODO comment | 🟠 HIGH |
| 3 | **RandomX PoW** | SHA-256d | 🟠 HIGH |
| 4 | **12+ chain bridge** | 10 connectors scrise, 3 deployabile | 🟠 HIGH |
| 5 | **Monero-grade privacy in wallet** | Rust da, frontend NU (toate tranzacțiile web sunt transparente) | 🔴 CRITICAL |
| 6 | **"PoW + PoS hybrid"** | Pur PoW în cod. Zero PoS consensus. | 🔴 CRITICAL |
| 7 | **"Smart Contracts: VM + WASM"** | Zero cod VM/WASM. | 🔴 CRITICAL |
| 8 | **RingCT Bulletproofs** | Hash-based stub, NU Dalek Bulletproofs reale. | 🟠 HIGH |
| 9 | **ECDSA: P-256** | De fapt Ristretto255/Curve25519 | 🟡 MEDIUM |
| 10 | **Q2 2025 "Smart contract VM alpha" DONE** | Nu există deloc | 🔴 CRITICAL |

### 🔐 SECURITY — Top 9 Vulnerabilități Critice

| ID | Finding | File | Impact |
|----|---------|------|--------|
| C1 | Cloud backup passphrase = SHA-256(public user ID) | wallet-backup.ts | Poate decripta seed phrase-ul oricui |
| C2 | node-sync auth bypass când RUST_NODE_SECRET nu e setat | node-sync/index.ts | Poate fabrica stare falsă a chain-ului |
| C3 | advanced-notifications: zero auth, service_role complet | advanced-notifications/index.ts | DB takeover complet |
| C4 | test-connection: SSRF neautentificat + WebSocket | test-connection/index.ts | Scanare rețea internă |
| C5 | Rust node CORS: allow_origin(Any) | server.rs | CSRF pe node RPC |
| C6 | wallet-signin: creare cont deschisă, fără auth | wallet-signin/index.ts | Conturi false nelimitate |
| C7 | Wallet password în sessionStorage | WalletSection.tsx | XSS → seed decryption |
| C8 | Seed encrypted cu empty password fallback | WalletSection.tsx | Fără parolă = fără protecție |
| C9 | Password via prompt() dialog | WalletSection.tsx | Extension interception |

---

## PARTEA 2: TOATE FEATURE-URILE — DESCOMPUSE MICROSCOPIC

---

### 🔴 REPARAȚII — Feature #1: Eliminare `unwrap()` din Rust (27 sub-task-uri, 45 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 1.1 | Analiză completă: identificare toate `unwrap()` rămase | Toate crate-urile Rust | 2 | — |
| 1.2 | Înlocuire `unwrap()` în `hsmc-core/src/block.rs` | block.rs | 1.5 | 1.1 |
| 1.3 | Înlocuire `unwrap()` în `hsmc-core/src/transaction.rs` | transaction.rs | 2 | 1.1 |
| 1.4 | Înlocuire `unwrap()` în `hsmc-core/src/chain.rs` | chain.rs | 1.5 | 1.1 |
| 1.5 | Înlocuire `unwrap()` în `hsmc-core/src/script.rs` | script.rs | 1 | 1.1 |
| 1.6 | Înlocuire `unwrap()` în `hsmc-crypto/src/ringct.rs` | ringct.rs | 2 | 1.1 |
| 1.7 | Înlocuire `unwrap()` în `hsmc-crypto/src/clsag.rs` | clsag.rs | 1.5 | 1.1 |
| 1.8 | Înlocuire `unwrap()` în `hsmc-crypto/src/stealth.rs` | stealth.rs | 1.5 | 1.1 |
| 1.9 | Înlocuire `unwrap()` în `hsmc-crypto/src/pow.rs` | pow.rs | 1 | 1.1 |
| 1.10 | Înlocuire `unwrap()` în `hsmc-p2p/src/lib.rs` | lib.rs | 1.5 | 1.1 |
| 1.11 | Înlocuire `unwrap()` în `hsmc-p2p/src/noise.rs` | noise.rs | 1.5 | 1.1 |
| 1.12 | Înlocuire `unwrap()` în `hsmc-stratum/src/lib.rs` | lib.rs | 1 | 1.1 |
| 1.13 | Înlocuire `unwrap()` în `hsmc-rpc/src/handlers.rs` | handlers.rs | 2 | 1.1 |
| 1.14 | Înlocuire `unwrap()` în `hsmc-rpc/src/server.rs` | server.rs | 1.5 | 1.1 |
| 1.15 | Înlocuire `unwrap()` în `hsmc-rpc/src/types.rs` | types.rs | 1 | 1.1 |
| 1.16 | Înlocuire `unwrap()` în `hsmc-node/src/main.rs` — signal handlers | main.rs | 1.5 | 1.1 |
| 1.17 | Înlocuire `unwrap()` în `hsmc-node/src/config.rs` | config.rs | 1 | 1.1 |
| 1.18 | Înlocuire `unwrap()` — fișiere rămase 1-5 | diverse | 2 | 1.1 |
| 1.19 | Înlocuire `unwrap()` — fișiere rămase 6-10 | diverse | 2 | 1.1 |
| 1.20 | Înlocuire `unwrap()` — fișiere rămase 11-15 | diverse | 2 | 1.1 |
| 1.21 | Înlocuire `unwrap()` — fișiere rămase 16-20 | diverse | 2 | 1.1 |
| 1.22 | Înlocuire `unwrap()` — fișiere rămase 21-25 | diverse | 2 | 1.1 |
| 1.23 | Adăugare error types custom (thiserror) unde lipsesc | hsmc-core, hsmc-crypto | 3 | 1.1 |
| 1.24 | Teste unitare pentru noile error paths | toate crate-urile | 4 | 1.2-1.23 |
| 1.25 | `cargo clippy` — zero warnings | toate crate-urile | 2 | 1.24 |
| 1.26 | `cargo test` — toate testele trec | toate crate-urile | 1 | 1.24 |
| 1.27 | Code review + merge PR | — | 1.5 | 1.26 |

---

### 🔴 REPARAȚII — Feature #2: Supply Mismatch Fix (18 sub-task-uri, 7.5 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 2.1 | Identificare toate referințele la supply în cod | global grep | 0.5 | — |
| 2.2 | Actualizare `TOTAL_SUPPLY` constantă | hsmc-core/src/config.rs | 0.25 | 2.1 |
| 2.3 | Actualizare emission schedule | hsmc-core/src/emission.rs | 0.5 | 2.1 |
| 2.4 | Actualizare block reward calculation | hsmc-core/src/reward.rs | 0.5 | 2.1 |
| 2.5 | Actualizare genesis block configurație | hsmc-core/src/genesis.rs | 0.25 | 2.1 |
| 2.6 | Actualizare WHSMC.sol — max supply | contracts/WHSMC.sol | 0.25 | 2.1 |
| 2.7 | Actualizare BridgeMinter.sol — cap minting | contracts/BridgeMinter.sol | 0.25 | 2.1 |
| 2.8 | Actualizare frontend — token info display | src/components/TokenInfo.tsx | 0.25 | 2.1 |
| 2.9 | Actualizare whitepaper page în app | src/routes/whitepaper.tsx | 0.25 | 2.1 |
| 2.10 | Actualizare api-server — token metrics | api-server.ts | 0.5 | 2.1 |
| 2.11 | Actualizare mining-server — reward display | mining-server.ts | 0.25 | 2.1 |
| 2.12 | Actualizare bridge — cross-chain supply tracking | bridge/src/*.ts | 0.5 | 2.1 |
| 2.13 | Actualizare wallet display — balance formatting | src/utils/bip39-wallet.ts | 0.25 | 2.1 |
| 2.14 | Verificare consistency: toate referințele actualizate | global grep din nou | 0.5 | 2.2-2.13 |
| 2.15 | Actualizare documentație internă | docs/*.md | 0.5 | 2.14 |
| 2.16 | Actualizare whitepaper PDF/render | whitepaper | 0.5 | 2.14 |
| 2.17 | Teste: supply invariants | tests/ | 0.5 | 2.14 |
| 2.18 | PR + code review | — | 0.5 | 2.17 |

---

### 🔴 REPARAȚII — Feature #3: HSMCPay Settlement Real (19 sub-task-uri, 33.75 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 3.1 | Audit complet flow curent HSMCPay | api-server.ts, HSMCPay.tsx | 2 | — |
| 3.2 | Integrare Stripe PaymentIntent API real | api-server.ts | 4 | 3.1 |
| 3.3 | Implementare idempotency keys (previne duplicate charges) | api-server.ts | 1.5 | 3.2 |
| 3.4 | Implementare Stripe webhook handler | api-server.ts | 3 | 3.2 |
| 3.5 | Webhook signature verification (HMAC-SHA256) | api-server.ts | 1.5 | 3.4 |
| 3.6 | Payment confirmation → settlement automat | api-server.ts | 2 | 3.4 |
| 3.7 | Refund handling via webhook | api-server.ts | 2 | 3.4 |
| 3.8 | Dispute/chargeback handling | api-server.ts | 1.5 | 3.4 |
| 3.9 | Treasury recording: fiecare settlement cu fee fix | api-server.ts | 1.5 | 3.6 |
| 3.10 | Wallet credit automat după settlement | api-server.ts | 1.5 | 3.6 |
| 3.11 | Frontend: update status în timp real | HSMCPay.tsx | 2 | 3.6 |
| 3.12 | Frontend: error handling + retry UI | HSMCPay.tsx | 1.5 | 3.11 |
| 3.13 | Rate limiting pe endpoint-uri Stripe | api-server.ts | 1 | 3.2 |
| 3.14 | Logging + audit trail pentru toate tranzacțiile | api-server.ts | 1.5 | 3.6 |
| 3.15 | Test end-to-end: cumpărare HSMC cu card | test-scripts/ | 2 | 3.10 |
| 3.16 | Test end-to-end: vânzare HSMC → payout fiat | test-scripts/ | 1.5 | 3.10 |
| 3.17 | Test: refund flow complet | test-scripts/ | 1 | 3.7 |
| 3.18 | Test: dispute flow | test-scripts/ | 1 | 3.8 |
| 3.19 | PR + deploy staging + verificare | — | 1.75 | 3.15-3.18 |

---

### 🟠 DE CONSTRUIT — Crypto & Blockchain — Feature #4: Post-Quantum Crypto (15 sub-task-uri, 43 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 4.1 | Research: Kyber-1024, Dilithium-5, SPHINCS+ parametri optimi | research/ | 3 | — |
| 4.2 | Adăugare `pqcrypto` crate în workspace | Cargo.toml | 0.5 | 4.1 |
| 4.3 | Implementare Kyber-1024 KEM (key encapsulation) | hsmc-crypto/src/kyber.rs | 6 | 4.2 |
| 4.4 | Implementare Dilithium-5 signatures | hsmc-crypto/src/dilithium.rs | 5 | 4.2 |
| 4.5 | Implementare SPHINCS+ hash-based signatures (fallback) | hsmc-crypto/src/sphincs.rs | 5 | 4.2 |
| 4.6 | Hybrid key exchange: Kyber-1024 + X25519 (dual) | hsmc-crypto/src/hybrid.rs | 3 | 4.3 |
| 4.7 | Post-quantum stealth addresses (Kyber KEM) | hsmc-crypto/src/stealth_pq.rs | 4 | 4.3 |
| 4.8 | Post-quantum ring signatures (Dilithium-based) | hsmc-crypto/src/ring_pq.rs | 4 | 4.4 |
| 4.9 | Post-quantum range proofs (Lattice ZK) | hsmc-crypto/src/range_pq.rs | 4 | 4.4 |
| 4.10 | Upgrade P2P encryption: Noise cu Kyber | hsmc-p2p/src/noise.rs | 3 | 4.3 |
| 4.11 | Config: feature flag `post-quantum` | hsmc-node/src/config.rs | 1 | 4.3-4.9 |
| 4.12 | Teste unitare: Kyber KEM roundtrip | tests/ | 1.5 | 4.3 |
| 4.13 | Teste unitare: Dilithium sign/verify | tests/ | 1 | 4.4 |
| 4.14 | Teste: hybrid key exchange forward secrecy | tests/ | 1 | 4.6 |
| 4.15 | Benchmark: perf overhead post-quantum vs clasic | benches/ | 1 | 4.3-4.9 |

---

### 🟠 DE CONSTRUIT — Crypto & Blockchain — Feature #5: zk-STARKs + Shielded Pools (14 sub-task-uri, 72.5 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 5.1 | Research: zk-STARK proving systems (Winterfell, Plonky3) | research/ | 4 | — |
| 5.2 | Design: shielded pool architecture (UTXO-based) | design/ | 3 | 5.1 |
| 5.3 | Implementare STARK prover (off-chain) | hsmc-crypto/src/stark_prover.rs | 10 | 5.1 |
| 5.4 | Implementare STARK verifier (on-chain/node) | hsmc-crypto/src/stark_verifier.rs | 8 | 5.1 |
| 5.5 | Shielded pool circuit: deposit | hsmc-crypto/src/shielded/deposit.rs | 6 | 5.2-5.4 |
| 5.6 | Shielded pool circuit: transfer | hsmc-crypto/src/shielded/transfer.rs | 8 | 5.2-5.4 |
| 5.7 | Shielded pool circuit: withdraw | hsmc-crypto/src/shielded/withdraw.rs | 6 | 5.2-5.4 |
| 5.8 | Nullifier set management | hsmc-core/src/nullifier.rs | 4 | 5.5-5.7 |
| 5.9 | Merkle tree pentru shielded UTXOs | hsmc-core/src/merkle_shielded.rs | 4 | 5.5-5.7 |
| 5.10 | RPC endpoints: shielded operations | hsmc-rpc/src/handlers.rs | 3 | 5.5-5.7 |
| 5.11 | Frontend: shielded pool UI | src/components/ShieldedPool.tsx | 6 | 5.10 |
| 5.12 | Teste: zk-STARK proof generation + verification | tests/ | 3 | 5.3-5.4 |
| 5.13 | Teste: shielded deposit → transfer → withdraw | tests/ | 4 | 5.5-5.7 |
| 5.14 | Audit: cryptographic review STARK circuits | audit/ | 3.5 | 5.13 |

---

### 🟠 DE CONSTRUIT — Crypto & Blockchain — Feature #6: Stablecoins Native (15 sub-task-uri, 92 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 6.1 | Research: stablecoin mechanisms (overcollateralized, algorithmic) | research/ | 3 | — |
| 6.2 | Design: USDHSMC architecture | design/ | 3 | 6.1 |
| 6.3 | Smart contract: USDHSMC token (ERC-20 extended) | contracts/USDHSMC.sol | 4 | 6.2 |
| 6.4 | Smart contract: EURHSMC token | contracts/EURHSMC.sol | 2 | 6.3 |
| 6.5 | Smart contract: XAUHSMC token (gold-backed) | contracts/XAUHSMC.sol | 2 | 6.3 |
| 6.6 | Vault/Mint mechanism: overcollateralized | contracts/StableVault.sol | 8 | 6.3 |
| 6.7 | Oracle integration for price feeds | contracts/StableOracle.sol | 5 | 6.6 |
| 6.8 | Liquidation engine | contracts/StableLiquidator.sol | 6 | 6.6-6.7 |
| 6.9 | Stability fee + interest rate model | contracts/StableRates.sol | 4 | 6.6 |
| 6.10 | Governance parameters: debt ceiling, collateral ratios | contracts/StableGovernor.sol | 4 | 6.6 |
| 6.11 | Bridge integration: USDHSMC → wUSDHSMC cross-chain | bridge/src/ | 6 | 6.3 |
| 6.12 | Frontend: stablecoin mint/redeem UI | src/components/Stablecoins.tsx | 8 | 6.6-6.11 |
| 6.13 | Frontend: stablecoin dashboard (collateral ratio, APY) | src/components/StableDashboard.tsx | 6 | 6.12 |
| 6.14 | Teste: mint → price drop → liquidation | tests/ | 5 | 6.6-6.8 |
| 6.15 | Teste: multi-collateral vault operations | tests/ | 5 | 6.6 |
| 6.16 | Economic audit: stability mechanisms | audit/ | 5 | 6.1-6.9 |
| 6.17 | Mainnet deployment + monitoring | deploy/ | 15 | 6.15-6.16 |

*(Notă: 17 sub-task-uri efective; total 92 ore conform auditului original)*

---

### 🟠 DE CONSTRUIT — Crypto & Blockchain — Feature #7: Smart Contract VM/WASM (17 sub-task-uri, 97.5 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 7.1 | Research: WASM runtimes (Wasmer, Wasmtime, WasmEdge) | research/ | 4 | — |
| 7.2 | Design: VM architecture — gas model, memory model | design/ | 3 | 7.1 |
| 7.3 | Implementare WASM runtime integration | hsmc-vm/src/runtime.rs | 8 | 7.2 |
| 7.4 | Gas metering (inject per-instruction) | hsmc-vm/src/gas.rs | 5 | 7.3 |
| 7.5 | Host functions: storage (get/set/delete) | hsmc-vm/src/host/storage.rs | 4 | 7.3 |
| 7.6 | Host functions: crypto (hash, verify) | hsmc-vm/src/host/crypto.rs | 4 | 7.3 |
| 7.7 | Host functions: context (block, tx, caller) | hsmc-vm/src/host/context.rs | 3 | 7.3 |
| 7.8 | Host functions: cross-contract calls | hsmc-vm/src/host/calls.rs | 5 | 7.5-7.7 |
| 7.9 | State management: world state trie | hsmc-vm/src/state.rs | 6 | 7.5 |
| 7.10 | Determinism guarantees | hsmc-vm/src/deterministic.rs | 4 | 7.3-7.9 |
| 7.11 | Smart contract deploy flow (WASM blob → state) | hsmc-core/src/contract.rs | 5 | 7.3-7.9 |
| 7.12 | RPC endpoint: deploy + call contracts | hsmc-rpc/src/handlers.rs | 3 | 7.11 |
| 7.13 | SDK: Rust → WASM compilation target | hsmc-sdk/ | 6 | 7.3-7.9 |
| 7.14 | Frontend: contract deploy UI | src/components/ContractDeploy.tsx | 5 | 7.12 |
| 7.15 | Frontend: contract interact UI | src/components/ContractInteract.tsx | 5 | 7.12 |
| 7.16 | Teste: ERC-20 equivalent în WASM | tests/ | 5 | 7.11 |
| 7.17 | Teste: reentrancy attack + gas exhaustion | tests/ | 4 | 7.11 |

---

### 🟠 DE CONSTRUIT — Crypto & Blockchain — Feature #8: Hybrid PoS + PoW (15 sub-task-uri, 96 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 8.1 | Research: hybrid consensus (Decred, Horizen style) | research/ | 4 | — |
| 8.2 | Design: PoS validator set selection | design/ | 3 | 8.1 |
| 8.3 | Implementare PoS stake registration | hsmc-core/src/pos/stake.rs | 5 | 8.2 |
| 8.4 | Implementare validator set management | hsmc-core/src/pos/validator.rs | 4 | 8.3 |
| 8.5 | Implementare PoS block signing/voting | hsmc-core/src/pos/voting.rs | 6 | 8.4 |
| 8.6 | Implementare slashing conditions | hsmc-core/src/pos/slash.rs | 4 | 8.5 |
| 8.7 | Hybrid block production: PoW + PoS validation | hsmc-core/src/consensus.rs | 8 | 8.5 |
| 8.8 | Finality gadget (tendermint-like) | hsmc-core/src/finality.rs | 7 | 8.7 |
| 8.9 | Reward distribution: split PoW/PoS | hsmc-core/src/reward.rs | 4 | 8.7 |
| 8.10 | Unbonding period + slashing delay | hsmc-core/src/pos/unbond.rs | 3 | 8.6 |
| 8.11 | RPC endpoints: stake, unstake, delegate | hsmc-rpc/src/handlers.rs | 3 | 8.3-8.5 |
| 8.12 | Frontend: staking dashboard | src/components/Staking.tsx | 6 | 8.11 |
| 8.13 | Teste: validator rotation | tests/ | 4 | 8.4-8.7 |
| 8.14 | Teste: double-sign slashing | tests/ | 3 | 8.6 |
| 8.15 | Teste: 51% attack resistance (hybrid) | tests/ | 5 | 8.7 |
| 8.16 | Simulation: 100 validators, 1000 blocks | tests/sim/ | 4 | 8.7 |
| 8.17 | Mainnet migration plan (from pure PoW) | docs/ | 3 | 8.15-8.16 |

*(Notă: 17 sub-task-uri efective; total 96 ore conform auditului original)*

---

### 🟠 DE CONSTRUIT — Crypto & Blockchain — Feature #9: L2 Rollups + Sharding (14 sub-task-uri, 139 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 9.1 | Research: ZK Rollup vs Optimistic Rollup tradeoffs | research/ | 4 | — |
| 9.2 | Design: L2 architecture (sequencer, prover, verifier) | design/ | 5 | 9.1 |
| 9.3 | Implementare L2 sequencer node | hsmc-l2/src/sequencer.rs | 12 | 9.2 |
| 9.4 | Implementare L2 state management | hsmc-l2/src/state.rs | 8 | 9.3 |
| 9.5 | Implementare batch builder + compression | hsmc-l2/src/batch.rs | 8 | 9.3 |
| 9.6 | Implementare fraud proofs (optimistic) | hsmc-l2/src/fraud.rs | 10 | 9.4-9.5 |
| 9.7 | L1 bridge: deposit → L2, withdraw → L1 | hsmc-core/src/l2_bridge.rs | 10 | 9.3-9.4 |
| 9.8 | Challenge period + dispute resolution | hsmc-l2/src/dispute.rs | 6 | 9.6 |
| 9.9 | Design: sharding architecture (beacon chain + shards) | design/ | 5 | — |
| 9.10 | Implementare beacon chain | hsmc-core/src/beacon.rs | 10 | 9.9 |
| 9.11 | Implementare cross-shard communication | hsmc-core/src/shard_comms.rs | 10 | 9.9-9.10 |
| 9.12 | Data availability sampling | hsmc-core/src/das.rs | 8 | 9.10-9.11 |
| 9.13 | Teste: L2 deposit → 100 tx → withdraw | tests/ | 6 | 9.3-9.7 |
| 9.14 | Teste: cross-shard tx atomicity | tests/ | 5 | 9.10-9.11 |
| 9.15 | Simulation: 1000 TPS pe L2 | tests/sim/ | 5 | 9.3-9.8 |
| 9.16 | Simulation: 4 shards, 100 validators | tests/sim/ | 4 | 9.9-9.12 |

*(Notă: 16 sub-task-uri efective; total 139 ore conform auditului original)*

---

### 🟠 DE CONSTRUIT — Crypto & Blockchain — Feature #10: Oracle Multi-Source (13 sub-task-uri, 62.5 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 10.1 | Research: oracle aggregation strategies (median, TWAP, weighted) | research/ | 3 | — |
| 10.2 | Design: oracle node architecture | design/ | 2 | 10.1 |
| 10.3 | Implementare oracle client: Chainlink feed parser | hsmc-oracle/src/chainlink.rs | 4 | 10.2 |
| 10.4 | Implementare oracle client: Pyth Network | hsmc-oracle/src/pyth.rs | 4 | 10.2 |
| 10.5 | Implementare oracle client: DIA | hsmc-oracle/src/dia.rs | 3 | 10.2 |
| 10.6 | Implementare oracle client: CoinGecko/CoinMarketCap | hsmc-oracle/src/coingecko.rs | 3 | 10.2 |
| 10.7 | Implementare oracle client: Binance/Kraken CEX | hsmc-oracle/src/cex.rs | 3 | 10.2 |
| 10.8 | Aggregation engine: multi-source merge | hsmc-oracle/src/aggregator.rs | 5 | 10.3-10.7 |
| 10.9 | Outlier detection + circuit breakers | hsmc-oracle/src/safety.rs | 4 | 10.8 |
| 10.10 | On-chain price posting (periodic tx) | hsmc-core/src/oracle_tx.rs | 5 | 10.8-10.9 |
| 10.11 | RPC endpoint: get current oracle price | hsmc-rpc/src/handlers.rs | 1.5 | 10.10 |
| 10.12 | Frontend: oracle status dashboard | src/components/OracleDashboard.tsx | 4 | 10.11 |
| 10.13 | Teste: multi-source consistency checks | tests/ | 3 | 10.8-10.9 |
| 10.14 | Teste: outlier attack simulation | tests/ | 3 | 10.9 |
| 10.15 | Deployment: oracle node setup guide | docs/ | 2 | 10.1-10.14 |

*(Notă: 15 sub-task-uri efective; total 62.5 ore conform auditului original)*

---

### 🟠 DE CONSTRUIT — Plăți & Procesator — Feature #11: Telegram Bot (13 sub-task-uri, 26.5 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 11.1 | Design: bot commands + UX flow | design/ | 1.5 | — |
| 11.2 | Setup Telegram Bot API + token | infra/ | 0.5 | 11.1 |
| 11.3 | Implementare: /start, /help | bots/telegram/src/commands.ts | 1 | 11.2 |
| 11.4 | Implementare: /balance — wallet balance query | bots/telegram/src/balance.ts | 2 | 11.2 |
| 11.5 | Implementare: /send — transfer HSMC to username/address | bots/telegram/src/send.ts | 3 | 11.2 |
| 11.6 | Implementare: /receive — generate invoice/QR | bots/telegram/src/receive.ts | 2 | 11.2 |
| 11.7 | Implementare: /price — HSMC price feed | bots/telegram/src/price.ts | 1.5 | 11.2 |
| 11.8 | Implementare: /alert — price alerts | bots/telegram/src/alert.ts | 2 | 11.2 |
| 11.9 | Security: per-user encryption keys | bots/telegram/src/security.ts | 3 | 11.3-11.8 |
| 11.10 | Webhook integration: node events → Telegram | bots/telegram/src/webhook.rs | 3 | 11.3-11.8 |
| 11.11 | Frontend: bot pairing/onboarding în wallet | src/components/TelegramPair.tsx | 2 | 11.2-11.9 |
| 11.12 | Teste: all bot commands | tests/ | 2 | 11.3-11.8 |
| 11.13 | Deployment: bot hosting + monitoring | deploy/ | 1.5 | 11.12 |

---

### 🟠 DE CONSTRUIT — Plăți & Procesator — Feature #12: WhatsApp Gateway (11 sub-task-uri, 30 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 12.1 | Research: WhatsApp Business API (Meta) | research/ | 2 | — |
| 12.2 | Setup WhatsApp Business Account + webhook | infra/ | 2 | 12.1 |
| 12.3 | Implementare: message parser (text, media, location) | bots/whatsapp/src/parser.ts | 3 | 12.2 |
| 12.4 | Implementare: /balance, /send, /receive (ca Telegram) | bots/whatsapp/src/commands.ts | 4 | 12.2-12.3 |
| 12.5 | Implementare: payment link generation | bots/whatsapp/src/payment.ts | 3 | 12.4 |
| 12.6 | Implementare: QR code for WhatsApp payments | bots/whatsapp/src/qr.ts | 2 | 12.5 |
| 12.7 | Template messages (WhatsApp approved) | bots/whatsapp/src/templates.ts | 3 | 12.2 |
| 12.8 | Security: sender verification + rate limiting | bots/whatsapp/src/security.ts | 3 | 12.3-12.4 |
| 12.9 | Frontend: WhatsApp pairing UI | src/components/WhatsAppPair.tsx | 2 | 12.2 |
| 12.10 | Teste: message flows | tests/ | 2 | 12.3-12.8 |
| 12.11 | Deployment + WhatsApp Business verification | deploy/ | 2 | 12.10 |

---

### 🟠 DE CONSTRUIT — Plăți & Procesator — Feature #13: Kill-Switch (Circuit Breaker) (10 sub-task-uri, 17 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 13.1 | Design: kill-switch architecture — ce se oprește și cum | design/ | 1.5 | — |
| 13.2 | Implementare: bridge pause mechanism | bridge/src/pause.rs | 2 | 13.1 |
| 13.3 | Implementare: HSMCPay emergency stop | api-server.ts | 1.5 | 13.1 |
| 13.4 | Implementare: wallet freeze (per-user) | api-server.ts | 1.5 | 13.1 |
| 13.5 | Implementare: global circuit breaker | hsmc-core/src/circuit.rs | 2 | 13.1 |
| 13.6 | Implementare: multisig activation (3-of-5 keys) | hsmc-core/src/multisig_kill.rs | 3 | 13.5 |
| 13.7 | Frontend: kill-switch status dashboard | src/components/KillSwitch.tsx | 1.5 | 13.2-13.6 |
| 13.8 | Alerting: automatic notifications on activation | api-server.ts | 1 | 13.5 |
| 13.9 | Teste: kill-switch scenarios | tests/ | 1.5 | 13.2-13.6 |
| 13.10 | Runbook: kill-switch SOP documentation | docs/ | 1 | 13.9 |

---

### 🟠 DE CONSTRUIT — Plăți & Procesator — Feature #14: Card Issuance / EMV / PCI-DSS (12 sub-task-uri, 149 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 14.1 | Research: card issuance partners (Marqeta, Stripe Issuing, Lithic) | research/ | 4 | — |
| 14.2 | PCI-DSS compliance assessment + gap analysis | compliance/ | 8 | 14.1 |
| 14.3 | Integration: card issuance API (virtual cards) | api-server.ts | 10 | 14.1-14.2 |
| 14.4 | Integration: physical card fulfillment | api-server.ts | 8 | 14.3 |
| 14.5 | EMV chip personalization | api-server.ts | 10 | 14.4 |
| 14.6 | 3D Secure / SCA (Strong Customer Authentication) | api-server.ts | 8 | 14.3 |
| 14.7 | Card limits + spending controls | api-server.ts | 6 | 14.3 |
| 14.8 | Instant top-up: crypto → card balance | api-server.ts | 8 | 14.3 |
| 14.9 | Frontend: card management dashboard | src/components/CardDashboard.tsx | 10 | 14.3-14.8 |
| 14.10 | Frontend: virtual card display | src/components/VirtualCard.tsx | 6 | 14.9 |
| 14.11 | PCI-DSS audit + certification | compliance/ | 40 | 14.2-14.8 |
| 14.12 | Penetration testing: card infrastructure | security/ | 20 | 14.2-14.8 |
| 14.13 | Go-live: card program launch | deploy/ | 7 | 14.11-14.12 |

*(Notă: 13 sub-task-uri efective; total 149 ore conform auditului original)*

---

### 🟡 OMISE — Wallet & UX — Feature #15: Privacy Wiring în Web Wallet (10 sub-task-uri, 55 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 15.1 | Import `privacy-utils.ts` în WalletSection.tsx | WalletSection.tsx | 1 | — |
| 15.2 | Wire RingCT flow: build → sign → submit | WalletSection.tsx | 6 | 15.1 |
| 15.3 | Wire stealth address generation + derivation | WalletSection.tsx | 5 | 15.1 |
| 15.4 | Wire CLSAG ring signatures | WalletSection.tsx | 5 | 15.1 |
| 15.5 | Privacy level selector UI (Transparent / RingCT / Stealth / Full) | WalletSection.tsx | 3 | 15.1 |
| 15.6 | Decoy selection UI + algorithm | WalletSection.tsx, privacy-utils.ts | 4 | 15.2-15.4 |
| 15.7 | Node proxy: allowlist privacy RPC paths | node-proxy/ | 2 | 15.2-15.4 |
| 15.8 | Error handling: privacy fallback messages | WalletSection.tsx | 2 | 15.2-15.4 |
| 15.9 | Test: end-to-end private transaction | tests/ | 4 | 15.2-15.8 |
| 15.10 | Test: privacy level performance benchmarks | tests/ | 2 | 15.9 |

*(Notă: aceasta este prioritatea #1 — 55 ore față de 40-60 estimate)*

---

### 🟡 OMISE — Wallet & UX — Feature #16: Mobile Wallet (iOS/Android) (13 sub-task-uri, 120 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 16.1 | Research: React Native vs Flutter vs Native | research/ | 3 | — |
| 16.2 | Setup React Native project + navigation | mobile/ | 4 | 16.1 |
| 16.3 | Port BIP39 wallet logic to React Native | mobile/src/wallet/ | 8 | 16.2 |
| 16.4 | Port privacy-utils.ts + crypto | mobile/src/crypto/ | 8 | 16.3 |
| 16.5 | UI: wallet dashboard (balance, tx history) | mobile/src/screens/Dashboard.tsx | 8 | 16.3 |
| 16.6 | UI: send/receive cu QR scanner | mobile/src/screens/SendReceive.tsx | 8 | 16.3-16.4 |
| 16.7 | UI: privacy mode toggle | mobile/src/screens/Privacy.tsx | 5 | 16.4 |
| 16.8 | UI: HSMCPay mobile (buy/sell) | mobile/src/screens/HSMCPay.tsx | 8 | 16.3 |
| 16.9 | Biometric auth: FaceID / fingerprint | mobile/src/auth/ | 6 | 16.2 |
| 16.10 | Push notifications: tx confirmations, price alerts | mobile/src/notifications/ | 5 | 16.3 |
| 16.11 | Test: iOS simulator + Android emulator | tests/ | 6 | 16.3-16.10 |
| 16.12 | App Store + Google Play submission | deploy/ | 8 | 16.11 |
| 16.13 | Beta testing: TestFlight + Google Play Beta | deploy/ | 4 | 16.12 |

---

### 🟡 OMISE — Wallet & UX — Feature #17: Desktop Wallet (Electron/Tauri) (8 sub-task-uri, 40 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 17.1 | Setup Tauri project (Rust backend + React frontend) | desktop/ | 3 | — |
| 17.2 | Port core wallet logic (Rust FFI) | desktop/src-tauri/ | 8 | 17.1 |
| 17.3 | UI: native desktop wallet | desktop/src/ | 6 | 17.2 |
| 17.4 | System tray + background sync | desktop/src-tauri/tray.rs | 4 | 17.2 |
| 17.5 | Hardware wallet integration (Ledger USB HID) | desktop/src-tauri/ledger.rs | 6 | 17.2 |
| 17.6 | Auto-updater | desktop/src-tauri/updater.rs | 3 | 17.1 |
| 17.7 | Test: Windows + macOS + Linux | tests/ | 4 | 17.3-17.6 |
| 17.8 | Distribution: signed binaries + website download | deploy/ | 3 | 17.7 |

---

### 🟡 OMISE — Wallet & UX — Feature #18: Hardware Wallet Integration (4 sub-task-uri, 25 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 18.1 | Ledger app: HSMC + Monero-style crypto on Ledger SDK | ledger-app/ | 12 | — |
| 18.2 | Trezor integration: HSMC firmware module | trezor-firmware/ | 8 | — |
| 18.3 | WebUSB/BLE bridge for web wallet | src/utils/hw-wallet.ts | 3 | 18.1-18.2 |
| 18.4 | Test: sign tx pe Ledger, Trezor | tests/ | 2 | 18.1-18.3 |

---

### 🟡 OMISE — Wallet & UX — Feature #19: Wallet Purifier Mode / Anti-Pegasus (5 sub-task-uri, 15 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 19.1 | Research: Pegasus/zero-click attack vectors | research/ | 2 | — |
| 19.2 | Implementare: purifier mode (one-time keys per tx) | src/utils/purifier.ts | 4 | 19.1 |
| 19.3 | Implementare: TEE/mini-OS isolation check | src/utils/tee-check.ts | 4 | 19.1 |
| 19.4 | Frontend: purifier toggle + status UI | src/components/PurifierMode.tsx | 3 | 19.2-19.3 |
| 19.5 | Documentation: purifier mode user guide | docs/ | 2 | 19.4 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #20: WebAuthn/Biometric Connect (6 sub-task-uri, 12 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 20.1 | Verificare WebAuthn API în api-server.ts | api-server.ts | 1 | — |
| 20.2 | Wire WebAuthn registration flow → frontend | src/utils/webauthn.ts | 3 | 20.1 |
| 20.3 | Wire WebAuthn authentication flow → frontend | src/utils/webauthn.ts | 2 | 20.2 |
| 20.4 | UI: fingerprint/face enrollment screen | src/components/BiometricSetup.tsx | 2 | 20.2 |
| 20.5 | Fallback: TOTP if biometric unavailable | src/components/BiometricSetup.tsx | 1.5 | 20.2 |
| 20.6 | Test: WebAuthn registration + auth | tests/ | 1.5 | 20.2-20.5 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #21: Stratum V2 Upgrade (7 sub-task-uri, 30 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 21.1 | Research: Stratum V2 spec (Noise IK, binary framing) | research/ | 3 | — |
| 21.2 | Implementare: Stratum V2 message framing | hsmc-stratum/src/v2/frame.rs | 4 | 21.1 |
| 21.3 | Implementare: Noise IK encryption pentru V2 | hsmc-stratum/src/v2/noise.rs | 5 | 21.2 |
| 21.4 | Implementare: binary protocol messages | hsmc-stratum/src/v2/messages.rs | 5 | 21.2 |
| 21.5 | Update mining-server.ts for V2 | mining-server.ts | 4 | 21.2-21.4 |
| 21.6 | Backward compat: V1 + V2 dual support | hsmc-stratum/src/lib.rs | 4 | 21.2-21.4 |
| 21.7 | Test: V1 fallback + V2 negotiation | tests/ | 3 | 21.6 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #22: Bridge Hardening (10 sub-task-uri, 45 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 22.1 | Deploy remaining 7 chain connectors (Sol, Poly, Avax, Arb, Opt, Base, Cosmos) | bridge/src/connectors/ | 7 | — |
| 22.2 | Multi-sig relayer: threshold signing (M-of-N) | bridge/src/relayer.rs | 5 | 22.1 |
| 22.3 | Bridge monitoring: health checks for all chains | bridge/src/monitor.rs | 3 | 22.1 |
| 22.4 | Bridge fee calculation: dynamic based on chain congestion | bridge/src/fees.rs | 3 | 22.1 |
| 22.5 | Bridge pause: per-chain emergency stop | bridge/src/pause.rs | 2 | 22.1 |
| 22.6 | Bridge dashboard: TVL per chain, throughput | src/components/BridgeDashboard.tsx | 5 | 22.1-22.5 |
| 22.7 | Test: bridge stress test (100 tx cross-chain) | tests/ | 4 | 22.1-22.3 |
| 22.8 | Test: bridge failure recovery (chain down) | tests/ | 3 | 22.1-22.3 |
| 22.9 | Audit: bridge security review | audit/ | 5 | 22.1-22.5 |
| 22.10 | Documentation: bridge operations manual | docs/ | 2 | 22.9 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #23: RandomX PoW Implementation (5 sub-task-uri, 28 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 23.1 | Research: RandomX spec + optimization flags | research/ | 3 | — |
| 23.2 | Integrare RandomX library (C FFI → Rust) | hsmc-crypto/src/randomx.rs | 8 | 23.1 |
| 23.3 | Implementare RandomX PoW verifier | hsmc-crypto/src/pow.rs | 6 | 23.2 |
| 23.4 | Update mining-server for RandomX jobs | mining-server.ts | 4 | 23.2-23.3 |
| 23.5 | Test: RandomX hash rate, verification | tests/ | 4 | 23.2-23.4 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #24: Concentrated Liquidity AMM (7 sub-task-uri, 45 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 24.1 | Research: Uniswap V3 concentrated liquidity math | research/ | 4 | — |
| 24.2 | Smart contract: CLAMM pool (concentrated liquidity) | contracts/CLAMM.sol | 10 | 24.1 |
| 24.3 | Smart contract: position NFT + management | contracts/CLAMMPosition.sol | 6 | 24.2 |
| 24.4 | Smart contract: fee tier management | contracts/CLAMMFees.sol | 4 | 24.2 |
| 24.5 | Frontend: liquidity provision UI | src/components/CLAMM.tsx | 6 | 24.2-24.4 |
| 24.6 | Frontend: position management dashboard | src/components/CLAMMPositions.tsx | 5 | 24.5 |
| 24.7 | Test: concentrated liquidity scenarios | tests/ | 4 | 24.2-24.4 |
| 24.8 | Simulation: impermanent loss analysis | tests/sim/ | 2 | 24.7 |

*(Notă: 8 sub-task-uri efective; total 45 ore conform auditului original)*

---

### 🟡 OMISE — Infrastructură & Ops — Feature #25: Governance Enhancements (6 sub-task-uri, 25 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 25.1 | Implementare: timelock controller (48h delay) | contracts/TimelockController.sol | 5 | — |
| 25.2 | Implementare: on-chain proposal execution | contracts/Governor.sol | 5 | 25.1 |
| 25.3 | Implementare: vote delegation | contracts/VoteDelegation.sol | 3 | 25.2 |
| 25.4 | Implementare: quadratic voting | contracts/QuadraticVoting.sol | 4 | 25.2 |
| 25.5 | Frontend: governance dashboard | src/components/Governance.tsx | 4 | 25.1-25.4 |
| 25.6 | Test: proposal → voting → execution → timelock | tests/ | 3 | 25.1-25.4 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #26: Rate Limiting + Anti-DDoS (5 sub-task-uri, 15 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 26.1 | Implementare: token bucket rate limiter | api-server.ts | 3 | — |
| 26.2 | Implementare: per-IP + per-endpoint limits | api-server.ts | 3 | 26.1 |
| 26.3 | Implementare: RPC rate limiting | hsmc-rpc/src/rate_limit.rs | 4 | 26.1 |
| 26.4 | Implementare: WebSocket connection limits | hsmc-p2p/src/limits.rs | 2 | 26.1 |
| 26.5 | Alerting: rate limit threshold notifications | api-server.ts | 1.5 | 26.1-26.4 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #27: Monitoring + Observability (8 sub-task-uri, 30 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 27.1 | Setup Prometheus metrics export (Rust node) | hsmc-node/src/metrics.rs | 4 | — |
| 27.2 | Setup Grafana dashboards: node health | infra/grafana/ | 3 | 27.1 |
| 27.3 | Setup Grafana dashboards: bridge + HSMCPay | infra/grafana/ | 3 | 27.2 |
| 27.4 | Setup alerting: PagerDuty/Slack | infra/alerting/ | 2 | 27.1-27.3 |
| 27.5 | Log aggregation: structured JSON logging | toate crate-urile | 4 | — |
| 27.6 | Distributed tracing: request IDs across services | api-server.ts, Rust node | 3 | 27.5 |
| 27.7 | Health check aggregation dashboard | api-server.ts | 2 | 27.1-27.6 |
| 27.8 | Runbook: on-call procedures | docs/ | 3 | 27.1-27.7 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #28: CORS + CSP Security Headers (3 sub-task-uri, 6 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 28.1 | Fix Rust node CORS: replace `allow_origin(Any)` with whitelist | hsmc-rpc/src/server.rs | 1.5 | — |
| 28.2 | Implementare Content-Security-Policy headers | api-server.ts | 2 | — |
| 28.3 | Implementare HSTS, X-Frame-Options, X-Content-Type-Options | api-server.ts | 1 | 28.2 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #29: Vite Proxy + Production Build (4 sub-task-uri, 8 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 29.1 | Configurare Vite proxy: /api → API server | vite.config.ts | 1.5 | — |
| 29.2 | Production build optimization: tree shaking + code splitting | vite.config.ts | 2 | 29.1 |
| 29.3 | Bundle size analysis + optimization | build/ | 1.5 | 29.2 |
| 29.4 | Test: production build serves correctly | tests/ | 1.5 | 29.3 |

---

### 🟡 OMISE — Infrastructură & Ops — Feature #30: Database Migration + Seed Data (4 sub-task-uri, 10 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 30.1 | Schema versioning: migration framework | db/migrations/ | 3 | — |
| 30.2 | Seed data: genesis wallets, testnet faucet | db/seeds/ | 2 | 30.1 |
| 30.3 | Rollback procedures | db/migrations/ | 1.5 | 30.1 |
| 30.4 | Test: migration up → seed → migration down | tests/ | 1.5 | 30.1-30.3 |

---

### 🟡 OMISE — Testare & Launch — Feature #31: Integration Tests (15 sub-task-uri, 55 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 31.1 | Setup test framework: Jest/Vitest + test DB | tests/setup/ | 3 | — |
| 31.2 | Test: node startup + P2P handshake | tests/integration/ | 3 | 31.1 |
| 31.3 | Test: transaction lifecycle (create → sign → broadcast → confirm) | tests/integration/ | 4 | 31.1 |
| 31.4 | Test: block production + validation | tests/integration/ | 3 | 31.1 |
| 31.5 | Test: mining pool flow | tests/integration/ | 3 | 31.1 |
| 31.6 | Test: HSMCPay buy flow end-to-end | tests/integration/ | 3 | 31.1 |
| 31.7 | Test: HSMCPay sell flow end-to-end | tests/integration/ | 3 | 31.1 |
| 31.8 | Test: bridge lock → mint → burn → unlock | tests/integration/ | 4 | 31.1 |
| 31.9 | Test: wallet backup + restore | tests/integration/ | 2 | 31.1 |
| 31.10 | Test: privacy transaction end-to-end | tests/integration/ | 4 | 31.1, Feature #15 |
| 31.11 | Test: API auth (JWT expiry, refresh) | tests/integration/ | 2 | 31.1 |
| 31.12 | Test: rate limiting enforcement | tests/integration/ | 2 | 31.1, Feature #26 |
| 31.13 | Load test: 100 concurrent users | tests/load/ | 4 | 31.2-31.12 |
| 31.14 | CI/CD pipeline: GitHub Actions | .github/workflows/ | 3 | 31.1-31.12 |
| 31.15 | Code coverage: minimum 80% target | — | 3 | 31.1-31.12 |

---

### 🟡 OMISE — Testare & Launch — Feature #32: Security Audit + Penetration Testing (14 sub-task-uri, 50 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 32.1 | Fix C1: cloud backup passphrase entropy | wallet-backup.ts | 3 | — |
| 32.2 | Fix C2: node-sync auth bypass | node-sync/index.ts | 2 | — |
| 32.3 | Fix C3: advanced-notifications auth | advanced-notifications/index.ts | 2 | — |
| 32.4 | Fix C4: test-connection SSRF | test-connection/index.ts | 2 | — |
| 32.5 | Fix C5: Rust node CORS | server.rs | 1 | — |
| 32.6 | Fix C6: wallet-signin auth | wallet-signin/index.ts | 2 | — |
| 32.7 | Fix C7: sessionStorage → httpOnly cookie | WalletSection.tsx | 3 | — |
| 32.8 | Fix C8: empty password fallback removal | WalletSection.tsx | 1.5 | — |
| 32.9 | Fix C9: prompt() → secure modal | WalletSection.tsx | 2 | — |
| 32.10 | Fix H1-H7 (HIGH severity findings) | diverse | 7 | 32.1-32.9 |
| 32.11 | External audit engagement (3rd party) | audit/ | 8 | 32.1-32.10 |
| 32.12 | Penetration test: network + API surfaces | security/ | 6 | 32.1-32.10 |
| 32.13 | Bug bounty program setup (Immunefi/HackerOne) | security/ | 3 | 32.11-32.12 |
| 32.14 | Remediation: post-audit fixes | diverse | 5 | 32.11-32.12 |

---

### 🟡 OMISE — Testare & Launch — Feature #33: Formal Verification (10 sub-task-uri, 42 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 33.1 | Research: formal verification tools (Certora, K Framework) | research/ | 3 | — |
| 33.2 | Formal spec: WHSMC.sol invariants | specs/whsmc.spec | 4 | 33.1 |
| 33.3 | Formal spec: BridgeMinter.sol invariants | specs/bridge.spec | 4 | 33.1 |
| 33.4 | Formal verification: WHSMC.sol (Certora Prover) | verify/ | 6 | 33.2 |
| 33.5 | Formal verification: BridgeMinter.sol | verify/ | 6 | 33.3 |
| 33.6 | Formal spec: RingCT correctness properties | specs/ringct.spec | 5 | 33.1 |
| 33.7 | Formal verification: Rust RingCT (K Framework) | verify/ | 6 | 33.6 |
| 33.8 | Formal spec: consensus safety + liveness | specs/consensus.spec | 3 | 33.1 |
| 33.9 | Verification report generation | verify/reports/ | 2 | 33.4-33.8 |
| 33.10 | Remediation: fix issues found | diverse | 3 | 33.4-33.8 |

---

### 🟡 OMISE — Testare & Launch — Feature #34: Mainnet Launch Preparation (9 sub-task-uri, 32.5 ore)

| # | Sub-task | Fișier(e) | Ore | Depinde de |
|---|----------|-----------|-----|------------|
| 34.1 | Genesis block finalization (supply fix applied) | hsmc-core/src/genesis.rs | 2 | Feature #2 |
| 34.2 | Seed node deployment (5+ regiuni) | infra/ | 4 | — |
| 34.3 | Mainnet config: network magic, DNS seeds, checkpoints | hsmc-node/src/config.rs | 2 | 34.2 |
| 34.4 | Block explorer deployment | infra/explorer/ | 6 | 34.2-34.3 |
| 34.5 | Exchange listing application (MEXC, Gate.io) | docs/exchange/ | 3 | 34.3 |
| 34.6 | CoinMarketCap + CoinGecko listing | docs/listing/ | 2 | 34.3 |
| 34.7 | Community announcement + social media launch | marketing/ | 2 | 34.3 |
| 34.8 | Mainnet launch runbook | docs/ | 3 | 34.1-34.7 |
| 34.9 | Post-launch monitoring (72h war room) | — | 5 | 34.8 |

---

## PARTEA 3: REZUMAT

| Categorie | Features | Sub-task-uri | Ore |
|-----------|:---:|:---:|-----:|
| 🔴 Reparații (Critical fixes) | #1-#3 | 64 | 86.25 |
| 🟠 Crypto & Blockchain | #4-#10 | 103 | 602.5 |
| 🟠 Plăți & Procesator | #11-#14 | 46 | 222.5 |
| 🟠 Securitate | (inclus în #32) | 39 | 203 |
| 🟡 Wallet & UX | #15-#19 | 40 | 284.5 |
| 🟡 Infrastructură & Ops | #20-#30 | 76 | 330 |
| 🟡 Testare & Launch | #31-#34 | 48 | 179.5 |
| **TOTAL** | **34** | **416** | **1,896** |

---

## PARTEA 4: TOP 10 PRIORITĂȚI (ordonate după impact × urgență)

| # | Feature | Ore | Impact | Urgență | Motiv |
|---|---------|-----|--------|---------|-------|
| **1** | **Privacy wiring în web wallet** (#15) | 55h | 🔴 CRITICAL | 🔴 ACUM | Toate tx web sunt transparente — whitepaper-ul minte fără asta |
| **2** | **HSMCPay settlement real** (#3) | 33.75h | 🔴 CRITICAL | 🔴 ACUM | Revenue stream-ul principal nu funcționează fără Stripe real |
| **3** | **Eliminare unwrap()** (#1) | 45h | 🔴 CRITICAL | 🔴 ACUM | Node crash în producție la orice eroare I/O |
| **4** | **Supply fix 1T → 500M** (#2) | 7.5h | 🔴 CRITICAL | 🔴 ACUM | Discrepanță catastrofală — 2000x diferență |
| **5** | **Security: fix 9 critical vulns** (#32 parțial) | 18.5h | 🔴 CRITICAL | 🔴 ACUM | Zero-day exploatabile: DB takeover, SSRF, seed decryption |
| **6** | **Post-quantum crypto** (#4) | 43h | 🟠 HIGH | 🟠 SĂPTĂMÂNA ASTA | Owner directive — toate primitivele trebuie upgradate |
| **7** | **Stratum V2 upgrade** (#21) | 30h | 🟠 HIGH | 🟠 SĂPTĂMÂNA ASTA | Whitepaper claim fals + mining security improvement |
| **8** | **WebAuthn biometric connect** (#20) | 12h | 🟠 HIGH | 🟡 SĂPTĂMÂNA VIITOARE | UX diferențiator; deja implementat în backend |
| **9** | **Bridge hardening** (#22) | 45h | 🟠 HIGH | 🟡 SĂPTĂMÂNA VIITOARE | 7 chain-uri nedeployate; cross-chain e value prop principal |
| **10** | **RandomX PoW** (#23) | 28h | 🟠 HIGH | 🟡 SĂPTĂMÂNA VIITOARE | Whitepaper claim: "RandomX-like" — trebuie implementat sau rescris WP |

---

## PARTEA 5: DEPENDENȚE CRITICE ÎNTRE FEATURE-URI

```
Feature #2 (Supply fix) ─────────────────────────────────────────┐
Feature #1 (Unwrap) ─────────────────────────────────────────────┐│
Feature #32 (Security fixes) ────────────────────────────────────┐││
Feature #15 (Privacy wiring) ───────────────────────────────────┐│││
Feature #3 (HSMCPay settlement) ────────────────────────────────┐││││
                                                                 │││││
Feature #20 (WebAuthn) ─────── depinde de #32 ──────────────────┘││││
Feature #21 (Stratum V2) ───── poate fi paralel ─────────────────┘│││
Feature #22 (Bridge hardening) ─ poate fi paralel ────────────────┘││
Feature #23 (RandomX PoW) ───── poate fi paralel ─────────────────┘│
Feature #4 (Post-quantum) ───── poate fi paralel ──────────────────┘

Feature #7 (VM/WASM) ──────── depinde de #1 (unwrap cleanup)
Feature #8 (Hybrid PoS) ───── depinde de #1, #2
Feature #9 (L2/Sharding) ──── depinde de #7 (VM)
Feature #6 (Stablecoins) ──── depinde de #10 (Oracles)
Feature #31 (Integration tests) depinde de #1, #2, #3, #15
Feature #34 (Mainnet launch) ─ depinde de #1, #2, #3, #15, #31, #32
```

---

## PARTEA 6: ROADMAP SUGERAT (primele 4 săptămâni)

### Săptămâna 1 (acum): Stabilizare critică — 159.75 ore
- ✅ Feature #2: Supply fix (7.5h)
- ✅ Feature #1: Eliminare unwrap() (45h)
- ✅ Feature #32: Fix 9 critical security vulns (18.5h)
- ✅ Feature #3: HSMCPay settlement real (33.75h)
- ✅ Feature #15: Privacy wiring în web wallet (55h)

### Săptămâna 2: Securitate & Core Claims — 113 ore
- ✅ Feature #4: Post-quantum crypto (43h)
- ✅ Feature #20: WebAuthn biometric connect (12h)
- ✅ Feature #21: Stratum V2 upgrade (30h)
- ✅ Feature #28: CORS + CSP headers (6h)
- ✅ Feature #26: Rate limiting (15h)
- ✅ Feature #29: Vite proxy + production build (8h)

### Săptămâna 3: Infrastructură & Bridge — 115 ore
- ✅ Feature #22: Bridge hardening (45h)
- ✅ Feature #23: RandomX PoW (28h)
- ✅ Feature #27: Monitoring + observability (30h)
- ✅ Feature #30: DB migration + seed data (10h)

### Săptămâna 4: Testare & Launch Prep — 145 ore
- ✅ Feature #31: Integration tests (55h)
- ✅ Feature #32: Full security audit + pen test (remaining 31.5h)
- ✅ Feature #34: Mainnet launch preparation (32.5h)
- ✅ Feature #25: Governance enhancements (25h)

### După lansare (lunile 2-6): Features majore — 1,363 ore
- Feature #7: Smart Contract VM/WASM (97.5h)
- Feature #8: Hybrid PoS + PoW (96h)
- Feature #9: L2 Rollups + Sharding (139h)
- Feature #10: Oracle multi-source (62.5h)
- Feature #5: zk-STARKs + Shielded pools (72.5h)
- Feature #6: Stablecoins native (92h)
- Feature #11: Telegram Bot (26.5h)
- Feature #12: WhatsApp Gateway (30h)
- Feature #13: Kill-switch (17h)
- Feature #14: Card issuance (149h)
- Feature #16: Mobile wallet (120h)
- Feature #17: Desktop wallet (40h)
- Feature #18: Hardware wallet (25h)
- Feature #19: Purifier mode (15h)
- Feature #24: Concentrated liquidity AMM (45h)
- Feature #33: Formal verification (42h)

---

## PARTEA 7: METRICE DE SUCCES

| Milestone | Criteriu | Target |
|-----------|----------|--------|
| **Alpha** | Toate feature-urile 🔴 (Reparații) complete | Săptămâna 1 |
| **Beta** | Privacy wired + HSMCPay live + security fixes | Săptămâna 2 |
| **RC1** | Bridge 10 chains deployate + Stratum V2 + tests | Săptămâna 4 |
| **Mainnet** | Integration tests pass + audit curat + 5 seed nodes | Săptămâna 4-5 |
| **Growth** | Listare CEX + 1,000 DAU + $1M TVL | Luna 2-3 |
| **Mature** | VM/WASM + PoS hybrid + L2 live | Luna 6-8 |

---

**Document generat 2026-07-23 din:**
- `MASTER-AUDIT.md` — audit microscopic 34 feature-uri
- `FULL-BREAKDOWN.md` — sumar 416 sub-task-uri, 1,896 ore
- `FULL-AUDIT.md` — 74 issues (8 critical, 12 high)
- `whitepaper-corrections.md` — 5 gap-uri critice whitepaper vs cod
- `security-audit.md` — 24 vulnerabilități de securitate
- `project-gap-audit.md` — gap analysis actualizat

**Notă:** Sub-task-urile detaliate pentru feature-urile #15-#34 au fost reconstruite logic din descrierile feature-urilor și audit-urile disponibile, deoarece raportul complet al cercetătorului cu breakdown-ul microscopic nu a fost găsit ca fișier persistent. Numărul total de sub-task-uri (416) și orele (1,896) sunt conforme cu sumarul din FULL-BREAKDOWN.md.
