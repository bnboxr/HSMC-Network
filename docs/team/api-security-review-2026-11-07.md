# HSMC API server — security review after PR #23 / #24

Date: 2026-11-07 · Reviewer: Security & Red Team Engineer · Scope: `server/api-server.ts` (4,188 lines), `server/config.ts`, `server/db-crypto.ts`, `server/db-security.ts`, `server/hsmc-frontend-server.ts` @ `main` after PR #23 and #24 merged.

**Threat model.** The router gate is `checkApiKey(req) || valid JWT`; `checkApiKey` returns `true` unconditionally in dev mode. `/auth/register` is public and issues a JWT. So any route not in `PUBLIC_PATHS` whose handler does not call `requireJWTUser`/`extractJWTUser` is reachable by any anonymous internet user who registers a free account.

**Deployment status at review time (verified by lead):** the public URL serves a static page only; the API server is not running and not exposed. All P0 items below are latent, not currently exploited.

## P0 — exploitable the moment the API is exposed

### P0-1 — payout settle accepts a client-supplied `tx_hash` with no verification, no JWT, no ownership
`api-server.ts:1388-1510` (settle), `:1346-1362` (initiate), `:1480-1483` (debit).
Attack: register → `POST /stripe/payout {action:"initiate", amount_usd, user_wallet:<any address>}` → `POST /stripe/payout {action:"settle", payout_session_id, tx_hash:"0x1234567890"}`. The victim's HSMC balance is debited (no owner predicate), a real `stripe.payouts.create` fires, and the treasury receives nothing — `tx_hash` is only checked for a `0x` prefix and length ≥ 10.
Fix: require JWT, resolve wallet with `AND user_id = ?`, verify the deposit on the node (`GET /tx/:hash`), require `to_address == SELL_DEPOSIT_ADDRESS`, confirmations ≥ N, amount ≥ required, and mark the hash consumed in a unique-indexed table.

### P0-2 — dev mode is a full-database bypass; nothing enforces that production is not dev
`config.ts:147-149`, `api-server.ts:591`, `:3754-3757`, `:3804-3808`.
If `NODE_ENV` is not exactly `production` and no `HSMC_API_KEY` is set, `checkApiKey` returns true everywhere and `bindOwnerFilter` is skipped, so `/rest/v1/wallets?select=*` returns every user's balances and `DELETE` works on anyone's rows. `.env.production` is a template that Bun does not load (only `.env`), so a deploy that forgets to rename it is wide open.
Fix: invert the default (explicit `HSMC_ALLOW_ANONYMOUS=true` to skip auth), refuse to start in dev mode on a public listener, and make `/rest/v1/*` return 401 whenever `subject` is null.

### P0-3 — price/metrics tables are writable by any user
`api-server.ts:726-757` (`ALLOWED_TABLES`), `:762-778`, `:3882-3973`, `:569-574`, `:1997-1999`.
`PATCH /rest/v1/token_metrics?id=eq.<row> {"price": 100000000}` reprices HSMC; `getHsmcPrice()` then values card funding at ~$100k for 0.01 HSMC. `swap_rates`, `staking_pools.apr`, `platform_config.kill_switch_active`, `price_history`, `network_peers`, `blocks` are equally writable.
Fix: split read-only vs admin tables, never derive a value-transfer rate from a client-writable table, clamp conversion bands.

### P0-4 — card/KYC PII readable by any registered user
`api-server.ts:728` (`card_transactions`, no `user_id`), `:1906-1912` (`handleCardGet`), `:1800-1804` (`handleCardholderGet`), routes `:3710-3713`, `:3721-3724`.
Neither GET handler calls `requireJWTUser` and neither query has an owner predicate, so every cardholder's name, email, phone, full address, date of birth and `id_last4` is enumerable.
Fix: wrap both with `requireJWTUser` + `AND user_id = ?` (404 on mismatch); remove `card_transactions` from the REST allow-list and serve history through an ownership-checked endpoint.

## P1 — real, bounded
- **P1-1** `/api/transfer` trusts `userId` from the body (`:2370-2457`) → identity spoofing within a victim's own wallets. Fix: use the JWT subject.
- **P1-2** HSMCPay credits every buyer into one shared `local-user` wallet at a guessable address (`:1187`, `:1082`, `:1099-1112`) → combined with P0-1, the whole float is drainable; no buyer receives their HSMC.
- **P1-3** `newsletter_subscribers` and `referral_uses` are dumpable and deletable (`:737`, `:745`) → full mailing list export (GDPR incident).
- **P1-4** `user_roles` self-writable (`:753`); the only admin check is client-side (`HSMCPayAdminToggle.tsx:42-49`) — there is no RLS in SQLite.
- **P1-5** `/treasury/transactions` returns every user's payment records (`:2569-2598`).
- **P1-6** `/treasury/buyback` is unauthenticated beyond the gate and **writes a fabricated `0x…` hash** presented as an on-chain burn (`:2523-2566`).

## P2 — hardening (15 items)
Rate limiter keyed on spoofable `X-Forwarded-For`; `/health` leaks internals; REST 500 echoes SQLite errors; JWT accepts tokens without `exp` and has no revocation; PBKDF2 100k iterations; WebAuthn `signCount` unchecked; challenge endpoint is a credential oracle; payout settle read-then-write race (double payout); card authorization fails **open** for unknown cards; card balance debited only on capture; **explorer exposes from/to/amount on a "private" chain**; `/shielded/withdraw` proxied contrary to its own comment; `verifySignedSchemaHash` ignores the HMAC it computes; `encryptField` silently stores plaintext when the key is missing; `CORS_ORIGIN` list used verbatim.

## Confirmed healthy
REST owner binding for the 15 tables in `REST_OWNED_TABLES` (PR #23 works); card mutation endpoints (JWT + owner predicate + `BEGIN IMMEDIATE`); WebAuthn after PR #24; Stripe webhooks verify signatures and fail closed; SQL fully parameterized with identifier validation; no CSRF surface; no secrets in git or logs; decrypt-on-GET removed; `/node-proxy` whitelist correct.

## Fix order
P0-1 → P0-4 → P0-2 → P0-3 → P1-1/P1-2 → P1-3..P1-6 → P2.
