# HSMC Network — Handoff complet

**Scop:** cine preia proiectul (owner, altă echipă, alt agent) trebuie să poată continua fără să
repete descoperirile. Tot ce urmează e verificat în cod pe `main`, cu `file:line` unde contează.

**Data handoff-ului:** 2026-11-07 · **Ultimul commit pe `main`:** vezi `git log -1` ·
**Repo:** https://github.com/bnboxr/HSMC-Network

**Documente înrudite (în repo):**
- `docs/ECOSYSTEM.md` — documentul master: identitate, componente, matrice de funcționalitate, model de date, ce nu e adevărat, întrebări pentru owner
- `docs/team/api-security-review-2026-11-07.md` — auditul de securitate al API-ului (4 P0, 6 P1, 15 P2)
- `docs/team/hsmcpay-gap-analysis-2026-11-07.md` — analiza money-safety HSMCPay (8 P0 de bani)
- `docs/team/production-readiness-review-2026-11-07.md` — ce lipsește pentru producție (gate-uri, backup, supraveghere)
- `docs/team/security-verification-plan-2026-11-07.md` — planul QA de 40 de cazuri pe P0-uri
- `docs/team/HSMC-CANONICAL-FACTS.md` — faptele canonice ale lanțului, ca fișier de referință
- `docs/team/owner-decisions-2026-12-19.md` — memoriul consolidat al deciziilor care țin de owner (D1–D21, cu ce blochează fiecare)

---

## 0. Pe scurt

HSMC Network este un L1 privacy-first scris în Rust, cu token wrapped pe EVM, portofel web, wallet
Android, mining PoW + Stratum V1, staking, DEX intern și un procesator de plăți (HSMCPay) peste
Stripe.

**Ce e real azi:** un nod Rust care minează și persistă blocuri **local, singur**, un API server cu
44 de tabele SQLite, un frontend web complet, un wallet Android cu 15 ecrane funcționale, contracte
Solidity scrise dar **nedeployate**, și biblioteci criptografice reale care **nu sunt conectate la
consens**.

**Ce nu e real azi:** nu există rețea publică (nodul nu deschide socket P2P), nu există mainnet,
confidențialitatea nu poate fi verificată de consens, wHSMC nu există pe nicio rețea, bridge-ul nu
există, treasury on-chain nu există, niciun audit extern nu a fost făcut, iar **nu a intrat niciodată
bani reali** (contul Stripe: 0 disponibil, 0 în așteptare, zero tranzacții).

**Regula care guvernează tot restul:** nimic nu se declară public ca funcțional dacă nu e verificabil
în cod sau on-chain. Documentul de față există exact pentru asta.

---

## 1. Bara de progres

Scară: `█` = gata și verificat · `▓` = scris, dar nu rulat/probat în producție · `░` = neînceput.
Procentele sunt **estimarea echipei**, nu o măsurătoare automată — baza fiecăreia e în secțiunea 3.

```
Ecosistem global          ▓▓▓▓▓░░░░░░░░░░░░░░░   28%

Lanț nativ (nod Rust)     ▓▓▓▓▓░░░░░░░░░░░░░░░   25%
Confidențialitate         ▓▓▓░░░░░░░░░░░░░░░░░   15%
wHSMC + bridge            ▓▓░░░░░░░░░░░░░░░░░░   10%
HSMCPay (plăți)           ▓▓▓▓▓▓░░░░░░░░░░░░░░   30%
API server + date         ▓▓▓▓▓▓▓▓▓▓▓░░░░░░░░░   55%
Frontend web              ▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░░   65%
Android                   ▓▓▓▓▓▓▓▓▓░░░░░░░░░░░   45%
Securitate                ▓▓▓▓▓▓▓░░░░░░░░░░░░░   35%
Producție / ops           ▓▓▓░░░░░░░░░░░░░░░░░   15%
Go-to-market              ▓▓░░░░░░░░░░░░░░░░░░   10%
```

Citirea pe scurt: **produsul e construit în proporție mare, dar nu e conectat și nu e sigur de
expus.** Blocajul nu mai e „mai scriem cod", ci „conectăm ce există, închidem P0-urile și demonstrăm
că merge".

---

## 2. Ce s-a făcut (cronologie cu PR-uri)

| PR | Ce a livrat | Stare |
|----|-------------|-------|
| #23 | P0-1: `/rest/v1` cu allow-list explicit de tabele, JWT owner-scoped, fără decrypt la GET (IDOR închis) | merged |
| #24 | P0-2: WebAuthn legat de JWT, verificare origin + rpIdHash, challenge-uri one-time corelate, hijack cross-user blocat cu 409, SPKI corect de 91 bytes, migrare pentru credențiale legacy | merged, verificat runtime (14/14 cazuri + PoC blocat) |
| #25 | Fapte false corectate în listings, pagini publice, docs și RPC: 1T → 500M, 60s → 120s, SHA3 → SHA-256d, org GitHub corectă, URL-uri moarte → TBD, `/whitepaper` nu mai publică 1T, `get_supply` folosește `MAX_SUPPLY` + `mined_supply(height)` cu teste unitare | merged |
| #26 | HSMCPay sell oprit **în cod** (`HSMCPAY_SELL_ENABLED=false` → 410 înainte de orice apel Stripe / scriere / modificare de balanță), buyback oprit (`TREASURY_BUYBACK_ENABLED=false`), hash-uri fabricate `0x`+UUID eliminate, referință reală Stripe în loc de „Tx Ref", 9 teste noi | merged |
| #27 | `docs/ECOSYSTEM.md` — documentul master al ecosistemului, 463 de linii, fiecare afirmație cu `file:line` | merged |

Ce s-a mai produs (în `docs/team/`): auditul de securitate al API-ului, analiza HSMCPay, review-ul
de producție, planul QA de 40 de cazuri, inventarul Android, fișa de fapte canonice.

---

## 3. Stadiul pe componente

Legendă stare: **livrat** = funcționează și a fost rulat · **parțial** = cod complet dar nu rulat în
condiții reale, sau funcționează cu o gaură documentată · **neînceput** = nu există.

### 3.1 Nodul Rust (`rust-node/`, 15 crates) — 25%

| Element | Stare | Detaliu |
|---|---|---|
| Lanț, blocuri, UTXO, mempool, fee market | livrat local | `hsmc-core`, persistat în RocksDB, genesis-only |
| Producător de blocuri | parțial | minează continuu; **ignoră ținta de 120s** (`_target_block_time_ms`, `main.rs:833`) |
| Rețea P2P | **neînceput** | `PeerRegistry` pornește gol (`main.rs:355`), niciun bootstrap/listen/dial în `main.rs`; modulul `hsmc-p2p` există (WebSocket + Noise), neconectat |
| Stratum | parțial | **V1** funcțional (vardiff, job cache, ban); V2 e TODO explicit (`hsmc-stratum/src/lib.rs:3-6`) |
| Verificare criptografică în consens | **neînceput** | `hsmc-core` nu depinde de `hsmc-crypto`; validatorul verifică doar format hex (`validator.rs:503-533`) |
| VM WASM, rollup, stablecoin, oracle | parțial | există și sunt expuse prin RPC, dar starea e in-memory, nu în blocuri |
| MPC, AMM, PoS | **neînceput** | crates orfane: `hsmc-mpc`, `hsmc-amm`, `hsmc-pos` nu sunt referite de nimeni |
| Verificare formală | **neînceput** | `hsmc-core/src/verification.rs` e integral `#[cfg(kani)]` — nu rulează în build normal sau CI |

### 3.2 Confidențialitate — 15%

Bibliotecile sunt reale: RingCT, CLSAG/LSAG, stealth addresses, Bulletproofs, Schnorr, BIP32,
post-cuantic (ML-DSA-87 / ML-KEM-1024). **Niciuna nu e verificată de consens.** Un proof valid și unul
inventat trec la fel. Portofelul trimite tranzacții transparente. Pool-ul zk-STARK (`hsmc-starks`)
funcționează ca side-ledger, nu e în validarea blocurilor.

### 3.3 wHSMC + bridge — 10%

`WHSMC.sol` și `BridgeMinter.sol` sunt scrise (ERC-20 + Permit + Burnable + AccessControl + Pausable,
8 decimale, cap 500M, minter = BridgeMinter, replay guard pe hash). **Nu au fost deployate niciodată**,
nu există `contracts/deployments/`, nu există adresă publicată.

**Închis (PR #39):** `hsmc-rpc/src/bridge.rs` are acum kill-switch `HSMC_BRIDGE_ENABLED`, implicit
false. `POST /bridge/lock` răspunde 410 cu `status: "bridge_disabled"` și `deployed: false`; logica
reală de lock/mint rămâne doar în spatele flagului. Adresele terțe (WMATIC, token ERC-20, BSC) și
`whsmc_contract()` au fost șterse din cod, la fel literalele Solana/XMR/BTC și `0xFeeVault…`.
Rutele de citire (`/bridge/status/:id`, `/bridge/stats`, `/bridge/verify-proof`, `/bridge/relay-queue`)
întorc zerouri/goală cu `bridge_enabled:false`, `deployed:false`, fără hash-uri, fără
`success_rate_pct: 100` inventat. Teste Rust: flag implicit off, 410 pe lock, payload fără `0x`/hash
de 64 hex, grep în sursă că adresele și `whsmc_contract` lipsesc. Rămân neatinse: placeholder-ele
`0x…1001`–`1005` din `hsmc-core/src/transaction.rs`, serviciul TS `bridge/src/` și textele de
marketing despre bridge din `RustNodePage`/`WhitepaperPage`.

### 3.4 HSMCPay — 30%

| Element | Stare |
|---|---|
| Cumpărare (Stripe PaymentIntent, Elements, webhook cu semnătură verificată, idempotență) | parțial — cod complet, **niciodată rulat împotriva Stripe**, nu există chei în mediu |
| Vânzare / payout | **oprit în cod** (410, flag implicit false) — corect, pentru că nu verifică depunerea on-chain și nu are rail de plată către utilizator |
| Buyback & burn | **oprit în cod** (410) — nu există contract de treasury |
| Fee schedule fix ($1 / $3 / $5 / $10 / $200) | livrat în cod, corect la toate pragurile |
| Rambursări, dispute, chargeback | **neînceput** |
| Treasury | doar un tabel local; **zero bani reali încasați vreodată** |

### 3.5 API server + date — 55%

`server/api-server.ts` (Bun + SQLite), compatibil cu gramatica REST Supabase, **44 de tabele**
(numărate la runtime; schema din git declară doar 36, restul sunt create inline în
`api-server.ts:265-331`). JWT + API key, criptare AES-256-GCM pe coloane, WebAuthn și TOTP
funcționale. **Nu e expus public** — și nu trebuie expus până nu se închid P0-urile din secțiunea 6.

### 3.6 Frontend web — 65%

React 18 + Vite + Tailwind + shadcn/ui, ~30 de rute (dashboard, portofel, explorer, mining, staking,
swap, HSMCPay, whitepaper, listing kit, mainnet hub), 46 de componente de feature, BIP39 în browser cu
AES-GCM la repaus, WebAuthn, trimitere de tranzacții prin `/node-proxy` fără fabricare de hash-uri.
Rulează live pe platformă. Ce lipsește: copy-ul de produs trebuie ținut sincron cu realitatea
(vezi `docs/ECOSYSTEM.md` §5).

### 3.7 Android — 45%

`android-native/` (Kotlin + Compose) e candidatul de publicare, **15 ecrane conectate** în
`AppNavGraph.kt:115-208`: creare/import portofel BIP39, deblocare biometrică, sold real din
`/utxo/{address}`, trimitere reală, istoric, setări. Keystore Android + `BiometricPrompt` reale.
Toate endpoint-urile pe care le cheamă există (`/node-proxy`: health, utxo, tx/submit, tx/{hash},
address/{address}/txs).

Audit de release (2026-12-19), blocaje:
- **Play Store:** `targetSdk = 34` (`app/build.gradle.kts:25`) → 35; fără `signingConfig` de release
  (`:38-52`), fără keystore, `.gitignore` nu ignoră `*.jks`; release-ul (R8 + shrinkResources)
  niciodată compilat — CI rulează doar `assembleDebug` (`.github/workflows/android.yml:84`).
- **Cheia de operator e în APK:** `HSMC_API_KEY` ajunge în `BuildConfig`
  (`build.gradle.kts:12-16,35`) și în fiecare APK de debug din CI (`android.yml:33,84`); trimisă ca
  `x-api-key` (`NodeClient.kt:188-192`). Cine dezarhivează APK-ul are cheia care deschide toate
  rutele ne-publice ale API-ului.
- **Fără API public:** `API_BASE_URL = https://hsmc-network.ctonew.app` (`:32`); API-ul nu e expus
  public, domeniul `hsmc.network` nu e înregistrat.
- **Tranzacțiile nu se semnează:** `SubmitTxRequest` nu are câmp de semnătură (`types.rs:37-50`);
  „Send" trimite o tranzacție nesemnată pentru orice adresă.
- **P1:** ecranul de import seed fără `FLAG_SECURE` (`ImportWalletScreen.kt:67-74`); lipsește
  `dataExtractionRules` (cerința R8); permisiuni nefolosite `VIBRATE`, `POST_NOTIFICATIONS`;
  `DEFAULT_NODE_URL` de emulator `http://10.0.2.2:8080` în release (`AppConstants.kt:34`);
  `User-Agent` nesetat explicit; `LOCAL_DEBUG_HOSTS` acceptat și în release.
- **`mobile/` (React Native): NU se publică.** Criptografie falsă (`mobile/src/services/crypto.ts:40-182`),
  hash-uri de tx fabricate (`api.ts:392-396`), PATCH direct pe `wallets.balance`, cleartext,
  `applicationId` identic cu `android-native/`. De arhivat.

Lipsesc: send-uri private, staking, mining, HSMCPay, hardware wallet.

### 3.8 Securitate — 35%

Închise și verificate runtime: P0-1 (IDOR pe REST) și P0-2 (WebAuthn / account takeover). Rămân
deschise 4 P0 de securitate + cele de bani (secțiunea 6). **Niciun audit extern** — nu există
auditor, raport sau URL, și nu se publică așa ceva până nu există.

### 3.9 Producție / ops — 15%

Fără contract de configurare, fără gate-uri de startup (13 propuse, G1–G13), fără backup, fără
supraveghere reală (alertele nu au unde ajunge), `cargo test` e `continue-on-error` în CI, iar
`HSMC_API_KEY` ajunge în APK. Detalii în `docs/team/production-readiness-review-2026-11-07.md`.

### 3.10 Go-to-market — 10%

Domeniul `hsmc.network` **nu e înregistrat**, deci toate URL-urile publice sunt TBD. Listings
(CoinGecko, MEXC/Gate) sunt pregătite dar nu se depun până nu există domeniu, audit și mainnet. Fără
parteneri, investitori, exchange-uri sau market maker — nimic din astea nu există în repo și nu se
inventează.

---

## 4. Ce e parțial — lista scurtă, cu ce lipsește exact

1. **Nodul minează, dar nu are rețea.** Lipsește: bootstrap peers, listen/dial loop, propagare de
   blocuri, un genesis public distribuit, un testnet.
2. **Blocurile se produc back-to-back.** Lipsește: cuplarea ajustării de dificultate la producător și
   respectarea țintei de 120s.
3. **Tranzacțiile trec fără verificare de semnătură.** Lipsește: dependența `hsmc-core → hsmc-crypto`
   și verificarea reală ECDSA/Schnorr/CLSAG în validator.
4. **HSMCPay cumpărare** — lipsește doar rularea reală cu chei Stripe de test și un test end-to-end.
5. **Bridge** — lipsește tot: deploy de contract, relayer, verificare de depunere. Acum trebuie
   *închis* (vezi secțiunea 7, pasul 1).
6. **VM / rollup / stablecoin / oracle** — funcționează demo, dar nu sunt în consens și nu persistă în
   blocuri.
7. **Staking / governance** — motoare reale în `hsmc-core`, dar fără PoS în spate și fără timelock la
   execuție.
8. **Android** — lipsește semnarea de release, `targetSdk` actual, și decizia owner-ului despre cum
   accesează aplicația nodul.
9. **Desktop / React Native mobile / Telegram / WhatsApp / copilot** — prezente, neverificate.

---

## 5. Ce nu e făcut deloc

Mainnet public · rețea P2P · confidențialitate în consens · wHSMC deployat · bridge funcțional ·
treasury on-chain · buyback & burn · rambursări/dispute · Stratum V2 · MPC în producție · AMM
on-chain · PoS/hybrid finality · audit extern · domeniu · listing pe exchange · Play Store · backup,
supraveghere, gate-uri de producție · harness QA executabil.

---

## 6. Blocaje P0 — de închis înainte de orice expunere publică

Din `docs/team/api-security-review-2026-11-07.md` și `docs/team/hsmcpay-gap-analysis-2026-11-07.md`:

1. **Fabricare de balanță prin REST** — `wallets.balance` e scriibil prin `/rest/v1`; orice user își
   poate crea sold.
2. **Payout cu hash neverificat** — settlement-ul se bazează pe un `tx_hash` trimis de client, fără
   JWT/ownership/verificare on-chain.
3. **Date de card / KYC fără autentificare** — `GET /cardholders/:id` nu verifică JWT
   (`api-server.ts:1864-1869`), spre deosebire de `handleCardCreate` (`:1874`).
4. **Mod dev = bypass complet al bazei de date** — fără `HSMC_API_KEY`, auth nu se aplică
   (`config.ts:140-149`).
5. **Creditare într-un cont hardcodat** (`local-user`) și **race de dublu payout**.
6. **Webhook care marchează procesat înainte de a face lucrul.**
7. **Tabele de preț scriibile** (`token_metrics`, `swap_rates`) — un user care poate seta prețul poate
   transforma balanță fabricată în payout real.
8. ~~**Adrese de contract străine în RPC-ul de bridge** + hash de depunere fabricat~~ — **închis (PR #39)**: bridge-ul e oprit implicit (`HSMC_BRIDGE_ENABLED=false`), `/bridge/lock` → 410, adresele șterse din cod (secțiunea 3.3).
9. **`/api/transfer` IDOR cross-user** — `userId` luat din body (`api-server.ts:2442`), niciodată
   comparat cu subiectul JWT; orice cont self-registered poate mișca wallet-urile altui user.
10. **Kill-switch-ul de sell incomplet** — `payout.paid` / `payout.failed` / `payout.canceled` în
   `handleStripeWebhook` (`:2385-2418`) nu verifică `HSMCPAY_SELL_ENABLED`.
11. **Mining-server creditează HSMC fără gate** — `server/mining-server.ts:543-573` creditează +50
   HSMC oricărei adrese; gate-ul WS trece când `MINING_API_KEY` e unset (`:106`).

Suplimentar, din harta căilor de bani (`docs/team/money-p0-fix-spec-2026-12-19.md`, addendum
2026-12-19): `/auth/register` e public și neconfirmat (orice gate „JWT required" e self-service),
`/stripe/create-payment-intent` creează PaymentIntents orfane, autorizarea de card aprobă carduri
necunoscute, iar alte 13 tabele sunt scriibile prin `/rest/v1`.
Niciuna nu e expusă public azi (API-ul nu rulează public), dar toate se activează la expunere.

**Spec de implementare (2026-12-19):** `docs/team/money-p0-fix-spec-2026-12-19.md` — pentru
fiecare din 1–7: `file:line`, exploatarea într-o propoziție, fixul minim, răspunsurile așteptate
și testul care dovedește că exploatarea e blocată. Ordinea recomandată: **4 → 1 → 7 → 3 → 5 → 6
→ 2** (4 primul: fără el niciun test nu poate rula în profil production-like; 2 ultimul).
Grupări care se fac într-o singură editare: {1, 3, 7} pe blocul `/rest/v1`, {5, 6} pe
`settleBuySession` + webhook, {2, 5} pe claim-ul atomic, {4} separat.

**Addendum A8–A17 (2026-12-19):** `docs/team/money-p0-fix-spec-addendum-A8-A17-2026-12-19.md` —
`/api/transfer` IDOR (A8), kill-switch sell lipsă pe webhook-ul de payout (A9), marker dev-mode (A10),
`/stripe/create-payment-intent` orfan (A12), mining-server care bate HSMC oricui (A13), card necunoscut
aprobat (A14), încă 8 tabele REST read-only (A15), `/stripe/payout/webhook` (A16),
`GET /treasury/transactions` fără scoping (A17); A11 (`/auth/register` public) e decizie de owner.
Ordinea PR-urilor: 4+A10 → A8 → 1+3+7+A15 → 5+6+A9+A12 → A14 → A13 → A17 → A16 (după sell on).

**Blocaj nou (nodul):** `GET /tx/:hash` (`rust-node/hsmc-rpc/src/handlers.rs:98-121`) întoarce
doar `{found, location, block_number, block_hash, tx}` — fără amount și fără to_address, pentru
că `Block.transactions` e `Vec<String>` (`hsmc-core/src/block.rs:230`). Verificarea depunerii din
itemul 2 **nu se poate implementa pe nodul de azi**; sell-ul rămâne oprit până când nodul
întoarce corpul tranzacției (sau un `/tx/:hash/detail`). Confirmările se pot calcula deja ca
`GET /info height − block_number`.

---

## 7. Următorii pași, în ordine

1. ~~**Închide bridge-ul în RPC**~~ — **făcut (PR #39)**: `HSMC_BRIDGE_ENABLED=false` implicit, `/bridge/lock` → 410,
   adresele terțe șterse din cod, `deployed: false` în toate răspunsurile, teste Rust care verifică absența lor.
2. **Închide P0-urile de bani** din secțiunea 6, după spec-ul din `docs/team/money-p0-fix-spec-2026-12-19.md`,
   în ordinea **4 → 1 → 7 → 3 → 5 → 6 → 2**, fiecare cu testele runtime care dovedesc că exploatarea e
   blocată (nu doar că „codul arată bine"). Testele existente care encodează vulnerabilitățile
   (`wallet.test.ts`, `full-flow.test.ts`, `hsmcpay-sell-disabled.test.ts`, `stripe*.test.ts`,
   `treasury.test.ts`, `helpers/api-server.ts`) se schimbă în același PR. Itemul 2 depinde de
   blocajul de nod de mai sus.3. **Rulează planul QA de 40 de cazuri** (`docs/team/security-verification-plan-2026-11-07.md`) și
   fă-l gate de release. Azi testele existente encodează 3 dintre vulnerabilități; `tests/security/`
   nu există încă. Planul de teste pentru P0-urile de bani (fișiere, profile OPEN/LOCKED/FLAG-ON,
   cazuri 1.1–7.9, testele existente care se schimbă) e în
   `docs/team/money-p0-test-plan-2026-12-19.md`. Blocate pe contractul de tx-detail al nodului:
   4 cazuri (hash refolosit, race, adresă greșită, sumă mică).
4. **Producție (DevOps):** contract de configurare, gate-uri G1–G13, backup, supraveghere cu livrare
   reală a alertelor, `cargo test` scos din `continue-on-error`.
5. **Repară jobul CI Rust.** `build`/`node-binary` eșuează la compilarea C++ a `librocksdb-sys` pe
   runner (cc-rs, OOM/eroare de compilare). E infrastructură, nu cod — dar până nu e reparat, nicio
   schimbare Rust nu e validată de CI.
6. **Android release:** `targetSdk` 35, semnare + keystore, scos `HSMC_API_KEY` din APK/CI, `FLAG_SECURE` pe importul de seed, `dataExtractionRules`, apoi pachet; `mobile/` arhivat.
7. **Go-to-market, doar după 1–4:** domeniu înregistrat, URL-uri reale în listings, audit extern,
   abia apoi depunere la exchange-uri.

---

## 8. Decizii care țin de owner (nu pot fi luate de echipă)

| Decizie | Opțiuni | Recomandarea echipei |
|---|---|---|
| Treasury | construim contract on-chain **sau** retragem public promisiunea de treasury verificabil / buyback | retragere până există contract și tranzacții reale |
| Wording confidențialitate în listings | „roadmap, nu livrat" — veto sau aprobare | aprobare: e singura variantă care rezistă la verificare |
| Android: acces la nod | prin API server **sau** RPC direct; cine semnează tranzacțiile | prin API server, semnare pe device |
| Android: ce aplicație se publică | `android-native/` (Kotlin) **sau** `mobile/` (React Native) | `android-native/`; `mobile/` are criptografie falsă și hash-uri fabricate |
| Android: autentificarea în API | cheia de operator în APK (extractibilă, deschide tot API-ul) **sau** JWT per user **sau** rută publică doar-pentru-portofel | JWT per user sau rută publică restrânsă; scoasă cheia din `BuildConfig` și din CI |
| Android: host-ul API de producție | domeniul + TLS + proxy `/node-proxy` | fără el, release-ul nu are backend |
| Android: keystore + Play Console | cine generează cheia de upload, cine o păstrează, ce cont Google | owner-ul; Play cere și politică de confidențialitate publicată |
| Android: semnarea tranzacțiilor | cine semnează și cu ce; „Send" se lansează înainte de verificare în consens? | nu se lansează „Send" nesemnat |
| Android: notificări | implementăm sau scoatem `POST_NOTIFICATIONS` + cardul din Settings | scoatem până există funcția |
| Domeniu | datele reale de registrant (nume, adresă, telefon, email) | fără ele nu există URL public |
| Stripe | chei de **test** pentru HSMCPay | fără ele fluxul de cumpărare rămâne „scris, niciodată rulat" |

**Memoriul consolidat (2026-12-19):** `docs/team/owner-decisions-2026-12-19.md` — 21 de decizii D1–D21
(tabelul de mai sus + cele din `docs/ECOSYSTEM.md` §6 + Android), fiecare cu starea de azi, opțiunile,
recomandarea echipei și ce blochează; plus 6 flag-uri pentru lead (inclusiv: comentariile din cod care
atribuie owner-ului decizia de sell-off/buyback-off din PR #26, care a fost a echipei).

---

## 9. Cum rulezi proiectul

**Cerințe:** Bun, Node 20+, Rust (pentru nod), JDK 17 + Android SDK 35 (pentru Android).

```bash
git clone https://github.com/bnboxr/HSMC-Network && cd HSMC-Network
bun install
cp .env.example .env          # completează ce ai nevoie; fără chei Stripe, HSMCPay răspunde 503

# frontend (Vite, port 5173)
bun run dev

# frontend + API în modul „producție locală"
bun run server/hsmc-frontend-server.ts     # :3000, proxy /api,/rest,/stripe,/treasury,/auth,/node-proxy
bun run server/api-server.ts               # :3001, SQLite

# nodul Rust (necesită toolchain Rust; vezi nota de mai jos)
cd rust-node && cargo run -p hsmc-node --release
#   RPC :8080 · Stratum :3333 · metrics :9090 · date în ./hsmc-data

# teste
bun run test            # vitest (unit/UI)
bun run test:integration # bun test tests/ (integrare API)
./node_modules/.bin/tsc --noEmit
```

**Variabile de mediu importante** (`.env.example`): `STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET`,
`JWT_SECRET`, `HSMC_API_KEY`, `DB_ENCRYPTION_KEY`, `HSMC_TREASURY_ADDRESS`, `CORS_ORIGIN`,
`HSMCPAY_SELL_ENABLED` (implicit **false**), `TREASURY_BUYBACK_ENABLED` (implicit **false**).

**Porturi:** 3000 frontend · 3001 API · 8080 RPC · 3333 Stratum · 9090 metrics.

---

## 10. Capcane cunoscute (verificate, nu presupuse)

1. **CI Rust e roșu din infrastructură.** `librocksdb-sys` nu se compilează pe runner (cc-rs,
   compilare C++). Nu bloca munca pe API/frontend din cauza asta, dar nu te baza pe CI pentru cod Rust.
2. **Testele de integrare au nevoie de `NODE_ENV=test` și `HSMC_API_KEY=""` explicit** în helper
   (`tests/helpers/api-server.ts`), altfel `.env`-ul local e încărcat automat de Bun și toate rutele
   ne-publice răspund 401.
3. **Schema din git nu descrie baza reală.** `server/schema.sqlite.sql` declară 36 de tabele; baza are
   44. Restul se creează inline în `api-server.ts:265-331`.
4. **`hsmc-core/src/verification.rs` e integral `#[cfg(kani)]`.** Nu rulează în build normal, deci nu
   există verificare formală în practică.
5. **Producătorul de blocuri ignoră ținta de timp.** Parametrul e `_target_block_time_ms` și nu e
   folosit; bucla minează cu pauză de 50 ms.
6. **Adresele terțe au fost scoase din `bridge.rs` (PR #39); bridge-ul e oprit implicit.** Rămân placeholder-e `0x…1001`–`1005` în `hsmc-core/src/transaction.rs` și texte de marketing în `RustNodePage`/`WhitepaperPage` — nu le afișa ca adrese reale.
7. **`mobile/` (React Native) nu a fost verificat** de nimeni. Tratează-l ca necunoscut.
8. **Nu rula `cargo build` cu memorie puțină** — compilarea RocksDB are nevoie de RAM; folosește
   `-j 1` sau `CARGO_BUILD_JOBS=1`. Directorul `/tmp/hsmc-target` de la o compilare anterioară ocupa
   3 GB; a fost șters.
9. **Nu commit-a runtime data:** `hsmc-data/`, `shielded_pool.json`, baze de date, chei, `.env`.

---

## 11. Ce a fost verificat și ce nu

**Verificat prin execuție:** PR #24 (14 cazuri de exploatare + PoC blocat), PR #26 (9 teste unitare,
134 teste de integrare, `tsc` curat), numărul de tabele (44, la runtime), faptele lanțului în cod,
adresele din `bridge.rs`, absența „1T" din paginile publice după #25.

**Verificat doar prin citirea codului:** tot restul din acest document — inclusiv stările din
secțiunea 3. „Livrat local" înseamnă „codul e complet și reachable", nu „a fost testat în producție".

**Neînceput sau necunoscut:** `mobile/`, `hsmc-oracle` (dacă ia prețuri reale), `hsmc-stablecoin` și
`hsmc-amm` dincolo de antete, `server/mining-server.ts`, `copilot-server.ts`.

---

## 12. Reguli de lucru pentru cine continuă

1. Nimic nu rămâne doar pe un computer: fiecare task se termină cu commit + push (vezi
   `docs/team/WORKFLOW.md`).
2. Nicio afirmație publică despre funcționalitate care nu e verificabilă în cod sau on-chain.
3. API-ul nu se expune public și nu se mută bani reali până când P0-urile nu sunt închise **și
   verificate prin teste runtime**.
4. Un singur task de scriere simultan; restul echipei lucrează în paralel pe analiză.
5. Când ceva nu e adevărat, se scrie în document că nu e adevărat — nu se rotunjește în sus.
6. **Fiecare schimbare actualizează acest fișier.** Orice modificare de cod, docs sau stare se
   termină cu HANDOFF.md adus la zi (componenta atinsă, ce s-a schimbat, pasul următor, bara de
   progres dacă s-a mișcat ceva real) și cu commit + push în **același** task. Un task care
   schimbă proiectul dar lasă HANDOFF.md în urmă e considerat neterminat.
7. `docs/ECOSYSTEM.md` se actualizează în același fel când schimbarea atinge ce este produsul sau
   ce poate face (capabilitate nouă, capabilitate scoasă, gate nou, rută nouă).
