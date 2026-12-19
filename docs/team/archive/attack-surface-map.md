# HSMC Network — Attack Surface Map (Criptografic)
**Data: 2026-07-23 | Analist: Crypto Researcher & Analyst**

## TL;DR — Cele mai critice 5 vulnerabilități

| # | Strat | Problemă | Atacabil AZI? |
|---|-------|----------|:---:|
| 1 | **P2P Network** | Zero criptare între noduri | ✅ Da |
| 2 | **API Server** | Zero autentificare | ✅ Da |
| 3 | **Mining Stratum** | WebSocket plaintext | ✅ Da |
| 4 | **AI Copilot** | Date financiare la provideri externi | ✅ Da |
| 5 | **Bridge** | Relayer single-signer | ✅ Da |

## Concluzia #1 (șocantă):

**Dacă HSMC ar fi atacat mâine, atacatorul NU ar folosi un computer cuantic. Ar folosi un simplu MITM proxy pe port 3001.**

4 din 8 straturi nu au NICIO criptare pe transport. Sunt atacabile AZI.

## Matricea de Risc Cuantic

| Primitivă | Atac cuantic | Înlocuire | Standard? |
|-----------|-------------|-----------|:---:|
| ECDSA (Ristretto) | Shor → 0-bit | Dilithium-5 | ✅ FIPS 204 |
| Schnorr | Shor → 0-bit | Dilithium-5 | ✅ FIPS 204 |
| Ring Sig (CLSAG) | Shor → de-anonimizare | Lattice ring sigs | ❌ Fără standard |
| Pedersen Commitments | Shor → sume expuse | Ajtai commitments | ❌ Fără standard |
| Bulletproofs | Shor → range proof spart | Lattice ZK | ❌ Fără standard |
| ECDH (X25519) | Shor → 0-bit | Kyber-1024 | ✅ FIPS 203 |
| SHA-256d (PoW) | Grover → 128-bit | SHA-512 | N/A |
| AES-256-GCM | Grover → 128-bit | Rămâne AES-256 | ✅ |

## 🔴 Atacabil AZI (clasic)

1. **P2P Network** — Noise protocol + transport encryption
2. **API Server** — JWT + RLS + TLS
3. **Mining Stratum** — wss:// + API key în header
4. **Frontend** — CSP, HttpOnly, seed în memorie
5. **privacy-utils.ts** — NU mai trimite spendPrivate în plaintext la localhost

## 🟡 Post-Quantum (prioritate)

6. **Dilithium-5** pentru ECDSA și Schnorr
7. **Kyber-1024** pentru stealth addressing

## 🟠 Research (fără standarde)

8. Ring signatures post-quantum
9. Confidential transactions post-quantum
10. BIP32 post-quantum
