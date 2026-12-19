# HSMC API — Security Verification Plan

Date: 2026-11-07 · Author: QA & Release Engineer · Derived from the security review, the code on `main`, and the existing test harness. Nothing executed (read-only delegation).

## The principle that makes or breaks the plan
A test that passes on vulnerable code is worthless. The P0-1 payout hole is **camouflaged**: with no Stripe key the handler returns 503 *before* the debit, so "victim balance unchanged" is green today and proves nothing. Every money case must assert three independent things: **flow** (status + which branch was reached), **call** (`stripe.payouts.create` counter = 0 / node consulted for the hash), and **state** (row unchanged). Only flow and call are red today.

## Harness
Reuse the committed helpers, do not invent a spawner:
- **OPEN** profile (`tests/helpers/api-server.ts`, port 13337) — anonymous reachability cases.
- **PROD** profile (`tests/helpers/api-server-prod.ts`, port 13338) — the real internet attacker: `NODE_ENV=production` + operator key.
- **LOCKED** profile (new, port 13339) — `NODE_ENV=development`, no key, no `HSMC_ALLOW_ANONYMOUS`; must refuse to start or 401 everything.

Every profile needs a fixed `JWT_SECRET` (so tokens can be forged for negative tests), `DB_ENCRYPTION_KEY`, `HSMC_TREASURY_ADDRESS`, `HSMC_NODE_RPC` pointing at a stub, and `HSMC_DISABLE_AUTOGEN=true` so the repo `.env` is never written. Rate limits (20/min `/auth/*`, 10/min `/stripe/*`) are the main harness failure mode — pace requests, never spoof `X-Forwarded-For` (the fix removes that trust).

## Mocks that make money movement testable offline
- **Stripe mock** with per-method call counters — proves a payout was never attempted.
- **Webhook signer** — `stripe.webhooks.constructEvent` is pure HMAC, so every webhook case runs offline with a placeholder key.
- **Node stub** on the `HSMC_NODE_RPC` port that logs every request and answers `GET /tx/:hash` — proves the settle fix actually verifies the deposit (0 requests today, ≥1 after) and removes the need for a running Rust node entirely.

## Cases (P0 first)
- **P0-1 payout** (6 cases): settle without auth → 401 not 503; attacker settles a victim's session → 404 and payout counter 0; fake hash → node consulted once and rejected; hash to the wrong address / short amount / too few confirmations → rejected; the same hash reused → 409; two concurrent settles → exactly one payout.
- **P0-2 dev mode** (4 cases): LOCKED profile must refuse to start or 401 `/rest/v1/*`; anonymous GET/DELETE of another user's wallet must fail; the owner-scoping control must stay green.
- **P0-3 price tables** (3 cases): `PATCH /rest/v1/token_metrics {"price":1e8}` → 403 and the row unchanged; table-driven sweep over `platform_config`, `swap_rates`, `staking_pools`, `price_history`, `network_peers`, `blocks`; card funding must not convert at an out-of-band price.
- **P0-4 card PII** (4 cases): the full chain `card_transactions` → `GET /cards/:id` → `GET /cardholders/:id` must be closed at **every** hop; the owner's own read must still work.
- **P1** (10 cases): `/api/transfer` body `userId` spoofing; buyer credit landing in the shared `local-user` wallet; newsletter/referral dumps; self-promotion to admin; `/treasury/transactions` cross-user leak; unauthenticated buyback with a fabricated hash.
- **P2** (13 cheap cases): XFF rate-limit bypass, `/health` internals, SQL error echo, JWT without `exp`, WebAuthn `signCount`, challenge oracle, card auth fail-open, card overdraw, explorer address leak, `/shielded/withdraw` proxy, schema-HMAC, plaintext encryption fallback, CORS list.

32 of 40 cases run with zero external services; the rest need only the Stripe mock.

## Corrections found while writing the tests
1. **P0-4 is worse than reported** — the chain is fully enumerable end-to-end; fixing only `cardholders` leaves the oracle open.
2. `encryptField` is not "silent": it writes `PLAINTEXT:` and warns. The real defect is that **startup succeeds** without a key.
3. **The existing test suite encodes three of the vulnerabilities** and must be updated inside the fix PR, deliberately — anonymous payout initiate expects 503, anonymous buyback expects 200, and several tests seed via anonymous REST. Otherwise the fix looks like it broke 40 tests and someone reverts it.

## Release gate
The API may be exposed publicly — and any real money may move — only when `bun test tests/security/` is green on the exact commit being deployed, with every P0 case passing **its red-signal assertion** (not just its state assertion), the positive controls still green (proving the fixes didn't just 404 everything), the P1 set green, and P2 green or each exception written down with an owner and a date. The suite must pass against both a PROD-profile instance and a LOCKED-profile instance, and the deployed configuration must be proven to run with `NODE_ENV=production`, an operator key, `DB_ENCRYPTION_KEY` and `JWT_SECRET`. Until then the API stays unexposed and HSMCPay runs on test keys only. A red, skipped or loosened P0 case blocks the gate outright.
