# Fix spec — money P0s in `server/api-server.ts` (main `a093883`)

Produced 2026-12-19 by Security & Red Team Engineer. Read-only analysis; nothing in the code was changed.
This is the implementation brief for the money-P0 PRs that follow the bridge RPC closure.

## Blocker found while reading the code — the node cannot verify a deposit

`GET /tx/:hash` (`rust-node/hsmc-rpc/src/handlers.rs:98-121`) returns, for a confirmed tx, only
`{found:true, location:"confirmed", block_number, block_hash, tx:"<hash string>"}` because
`Block.transactions` is `Vec<String>` (`hsmc-core/src/block.rs:230`). There is **no amount, no
to_address, no confirmations**. "Verify the deposit on the node, require to_address ==
SELL_DEPOSIT_ADDRESS, confirmations >= N, amount >= required" is **not implementable against
today's node**. Confirmations are computable as `GET /info height − block_number`. Item 2 below
depends on a rust-node change (return the tx body or add `/tx/:hash/detail`) or the sell flow
stays off permanently.

---

### 1. Balance minting via `/rest/v1`
- **Location:** `ALLOWED_TABLES` `api-server.ts:748-779` (`wallets` at :777); `REST_BLOCKED_COLUMNS` :806-814 (no `balance`); POST body column check :3928-3935; PATCH body column check :3975-3982; `bindOwnerValue` :832-839 (binds `user_id` only). Schema `wallets` :222-225.
- **Exploit:** any free account does `POST /rest/v1/wallets {"address":"x","balance":1000000000}` (or `PATCH /rest/v1/wallets?id=eq.<own>` with `{"balance":...}`); `balance` is accepted because only `user_id` is bound, not the money column.
- **Fix:** add a per-table write denylist and apply it in both body loops (after :3934 and after :3981): `const REST_WRITE_BLOCKED_COLUMNS: Record<string, ReadonlySet<string>> = { wallets: new Set(["balance","staked_balance"]) }` → reject the whole request. On POST to `wallets`, if `balance`/`staked_balance` are absent, default both to `0` — otherwise the row is NULL and `UPDATE wallets SET balance = balance + ?` (:1126) silently no-ops, losing the credit. Do **not** put `balance` into `REST_BLOCKED_COLUMNS`: that set also gates SELECT/filter (:3864-3875) and would break `GET /rest/v1/wallets?select=balance` (wallet.test.ts:202, full-flow.test.ts:82).
- **Response after fix:** `403 {"error":"Column \"balance\" cannot be written via the REST API"}`; POST without the key → `201` with `balance: 0`.
- **Proof test:** register → `POST /rest/v1/wallets {address, balance: 1e9}` → 403 and `GET /rest/v1/wallets?select=*` has 0 rows; `POST {address}` → 201, `balance === 0`; `PATCH ?id=eq.<own> {"balance":5}` → 403 and the row still 0. Red signal today: 201 with `balance: 1e9`.

### 2. Unverified payout settlement
- **Location:** `handleStripePayout` :1317-1559; `initiate` :1345-1427 (`user_wallet` from body :1362-1365, wallet lookup by address only :1387-1389, session `user_id = userWallet` :1409-1416); `settle` :1429-1556 (`tx_hash` only shape-checked :1437-1439, session lookup no owner :1441-1443, wallet lookup by address :1479-1482, `stripe.payouts.create` :1506-1511, debit by address :1522-1525). Kill switch :1334-1341.
- **Exploit:** with no JWT and no ownership check, any caller settles any payout session with any `0x...` string >= 10 chars; the victim's wallet (looked up by the address stored in the session) is debited, Stripe pays out, and nothing was ever deposited.
- **Fix (five parts, all needed):**
  1. `const auth = await requireJWTUser(req)` at the top of `handleStripePayout`, **before** the kill switch (:1334).
  2. `initiate`: wallet lookup `WHERE address = ? AND user_id = ?` with `auth.userId`; write `user_id = auth.userId` into `payment_sessions` (:1413) and keep the address in `card_holder`.
  3. `settle`: `SELECT * FROM payment_sessions WHERE session_id = ? AND processor='payout' AND user_id = ?` with `auth.userId` → 404 on miss (no existence oracle).
  4. Deposit verification: `GET ${NODE_RPC_URL}/tx/${txHash}`; require `found === true && location === "confirmed"`; confirmations = `(GET /info).height − block_number` >= 6. **Amount and to_address are unobtainable today** (see blocker). Until the node returns the tx body, this handler must return `409` "deposit verification unavailable" rather than settle, and the flag stays `false`.
  5. One-time hash: `CREATE UNIQUE INDEX IF NOT EXISTS idx_payment_sessions_settlement_tx_hash ON payment_sessions(settlement_tx_hash)` in `SCHEMA_SQL`; claim the hash in the atomic UPDATE of item 5; a reused hash → 409.
- **Response after fix:** `401 {"error":"Authentication required — valid JWT token needed"}` (no token) · `404` (not your session) · `409` (hash already consumed / already settled / verification unavailable) · `400` (hash not `0x`+hex, length != 66). Never 503 before auth.
- **Proof test:** user A registers and initiates with a JWT; user B registers and posts `{action:"settle", payout_session_id: A's, tx_hash:"0x"+"ab"x32}` → **404**, Stripe stub's `payouts.create` counter **0**, A's balance unchanged; then A's own settle with the same hash → node stub logged >=1 request (0 today) and rejected. Because the flag is off, this needs a flag-on profile (`HSMCPAY_SELL_ENABLED=true` + `HSMC_NODE_RPC` stub + Stripe stub) or the test proves nothing. A second case that runs with the flag **off** in the OPEN profile: anonymous `POST /stripe/payout` → **401** (today 410/503).

### 3. `GET /cardholders/:id` without a JWT check
- **Location:** `handleCardholderGet` :1864-1868 (no auth, `WHERE id = ?`); route :3786-3789. Same defect: `handleCardGet` :1970-1976, route :3797-3800. `card_transactions` in `ALLOWED_TABLES` :750 with no `user_id` column (schema :319-329).
- **Exploit:** any registered user GETs `/cardholders/<uuid>` and reads name, email, phone, full address, date of birth and `id_last4` of any cardholder; `/cards/<id>` and `/rest/v1/card_transactions?select=*` complete the enumeration.
- **Fix:** make both handlers `async`, `const auth = await requireJWTUser(req)` first, then `SELECT ... WHERE id = ? AND user_id = ?`, 404 on mismatch. Remove `card_transactions` from `ALLOWED_TABLES`. (This is exactly the shape `handleCardFreeze` :1981-1985 already uses.)
- **Response after fix:** `401` without a token; `404` for another user's id; `200` with the row for the owner.
- **Proof test:** A creates a cardholder (JWT); B (own JWT) `GET /cardholders/{A's id}` → 404 and the body contains no email/phone/DOB; A `GET /cardholders/{A's id}` → 200. Red signal today: B gets 200 with A's PII. The A case is the existing positive control `tests/card-issuance.test.ts:79-87` and stays green.

### 4. Dev mode = full DB bypass
- **Location:** `config.ts:147-149`; `checkApiKey` `api-server.ts:612-617`; REST gate :3830-3833; owner binding skipped when `subject` is null :3881, :3936, :3983; startup banner :462-466; `Bun.serve` :4196-4208 (no `hostname` → binds every interface).
- **Exploit:** on any host where `NODE_ENV` is not literally `production` and no operator key was set (including the auto-generated one), `checkApiKey` returns true for everything: `/rest/v1/wallets?select=*` returns every balance, `DELETE /rest/v1/wallets?id=eq.<victim>` works, `/api/transfer` and `/treasury/buyback` are open.
- **Fix:** `isDevMode: nodeEnv !== "production" && process.env.HSMC_ALLOW_ANONYMOUS === "true"` — drop the `autogenerated`/`HSMC_API_KEY_AUTOGENERATED` terms entirely. Keep `authSummary().mode === "dev"` as the label (health.test.ts:30 asserts it). Add `hostname: "127.0.0.1"` to `serverOptions` when `IS_DEV_MODE`, so an anonymous server can never be a public listener. In `tests/helpers/api-server.ts:37-52` add `HSMC_ALLOW_ANONYMOUS: "true"`.
- **Response after fix:** with no `HSMC_ALLOW_ANONYMOUS`: every non-public route → `401 {"error":"Unauthorized"}`; `/rest/v1/*` with no JWT → `401 {"error":"Authentication required — valid JWT token needed"}`.
- **Proof test:** LOCKED profile (`NODE_ENV=development`, `HSMC_API_KEY` unset, no `HSMC_ALLOW_ANONYMOUS`): anonymous `GET /rest/v1/wallets?select=*` → 401 (today 200 with every wallet); anonymous `DELETE /rest/v1/wallets?id=eq.<victim>` → 401 and the row survives. Positive control: the same GET with a JWT returns only the caller's rows.

### 5. Hardcoded `local-user` crediting and the double-payout race
- **Location:** `payment_sessions` INSERT `user_id = "local-user"` :1213; `settleBuySession` `session.user_id ?? "local-user"` :1103; `UPDATE wallets ... WHERE user_id = ?` :1125-1128 (credits **every** wallet row of the account); fallback INSERT with a user-id-derived address :1131-1137; check→await→debit :1449 → :1506 → :1522.
- **Exploit A:** every card buyer's HSMC is credited to one shared `local-user` account, and the UPDATE credits all of that account's wallet rows — any buyer can then spend another buyer's balance (and with item 1, drain the float). **Exploit B:** two concurrent `settle` calls on one payout session both pass `status !== "settled"`, both call `stripe.payouts.create`, both debit → two payouts for one burn.
- **Fix A:** `requireJWTUser` in `handleStripeCheckout` (both actions) and insert `user_id = auth.userId` at :1213; in `settleBuySession` refuse when `session.user_id` is empty or equals the sentinel `"local-user"` (`{ok:false,status:409,error:"Payment session has no owner account"}`); target exactly one wallet — `SELECT id FROM wallets WHERE user_id=? ORDER BY is_primary DESC, created_at ASC LIMIT 1`, then `UPDATE wallets SET balance = COALESCE(balance,0) + ? WHERE id = ?`; wrap the whole (fully synchronous) `settleBuySession` body in `BEGIN IMMEDIATE`/`COMMIT` so "mark settled" (:1119) and "credit" (:1125) cannot separate.
- **Fix B:** atomic claim **before** the await, and never hold a transaction across an `await`: `BEGIN IMMEDIATE; UPDATE payment_sessions SET status='settling' WHERE session_id=? AND user_id=? AND status='pending'`; `changes !== 1` → ROLLBACK, `409`; COMMIT. Then `stripe.payouts.create(params, { idempotencyKey: \`payout_${payoutSessionId}\` })`. On Stripe error: `UPDATE payment_sessions SET status='pending' WHERE session_id=? AND status='settling'` then 503. Then debit + treasury row + `status='settled'` in a second `BEGIN IMMEDIATE`/COMMIT.
- **Response after fix:** the loser of the race gets `409 {"error":"Payout session is already being settled"}`; one 200, one payout id, one debit. A buy with no owner session → 409, no credit.
- **Proof test:** (a) buy: webhook `payment_intent.succeeded` for a session owned by A credits A's primary wallet exactly once and `SELECT COUNT(*) FROM wallets WHERE user_id='local-user'` is 0. (b) race: wallet seeded 100 HSMC, two concurrent `settle` with the same session id → exactly one 200 and one 409, `payouts.create` counter === 1, balance debited once.

### 6. Webhook marks processed before doing the work
- **Location:** `webhook_events` INSERT before the switch :2141-2153; `settle_failed` returns **200** :2179-2183; `no_session_found` returns 200 :2172-2175; catch-all returns **200** :2424-2429.
- **Exploit:** Stripe is told 200 and the event row says "done" before the credit is applied — if `settleBuySession` fails or the process dies, the customer is charged, never credited, and Stripe never retries.
- **Fix:** keep the pre-INSERT as the concurrency claim, but on **every** failure path `DELETE FROM webhook_events WHERE id = ?` (event.id) and return `500`, so the retry is not skipped and Stripe re-delivers: the `settle_failed` branch, the `no_session_found` branch, and the catch-all. Keep 200 for `already_processed` and the `default` unhandled type.
- **Response after fix:** `200 {"received":true,"status":"settled"}` only when the credit actually landed; `500 {"error":"...","retry":true}` when it did not.
- **Proof test:** sign a `payment_intent.succeeded` with a placeholder webhook secret for a session that cannot settle (no owner) → expect **500** and `SELECT COUNT(*) FROM webhook_events WHERE id=<event>` = 0; repair the session, re-post the identical event → 200 and the credit lands exactly once.

### 7. Writable price tables
- **Location:** `ALLOWED_TABLES` :748-779 (`token_metrics` :771, `swap_rates` :770, `price_history` :764, `staking_pools` :768, `platform_config` :762, `network_peers` :757, `blocks` :749); `getHsmcPrice` :591-596; consumers :1092-1095, :1167-1170, :1368-1371, :1472-1475, and `handleCardFund` :2062-2063; POST/PATCH branches :3895-4029.
- **Exploit:** `PATCH /rest/v1/token_metrics?id=eq.<row> {"price":1e8}` reprices HSMC; `handleCardFund` then converts 0.01 HSMC into $1,000,000 of card balance, and the buy/sell pricing reads the same table.
- **Fix:** add `const REST_READONLY_TABLES: ReadonlySet<string> = new Set(["token_metrics","swap_rates"])` and reject POST/PATCH/PUT/DELETE on those tables with 403 (one guard next to the allow-list check at :3836, before the body is parsed). Keep `price_history`, `staking_pools`, `platform_config` writable in this change — the SPA writes `price_history` (PriceChart.tsx) and `platform_config` (HSMCPayAdminToggle.tsx), so making them read-only is a separate change with frontend impact. `SwapPanel.tsx:130-131` only **reads** `swap_rates`/`token_metrics`, so those two are safe.
- **Response after fix:** `403 {"error":"Table \"token_metrics\" is read-only via the REST API"}`.
- **Proof test:** seed a `token_metrics` row → `PATCH /rest/v1/token_metrics?id=eq.<row> {"price":1e8}` → 403 and `GET` still shows the old price; then `POST /cards/<id>/fund {amount_hsmc: 0.01}` and assert the USD credit used the seeded price (not 1e6). Red signal today: 200 and the row changes.

---

## Order, shared changes, test fallout

**Order: 4 → 1 → 7 → 3 → 5 → 6 → 2.** (4 first because it is the multiplier for every other test: until anonymous access is gone you cannot verify a fix in a production-like profile. 1 and 7 are the mint→cash conversion chain and both live in the same `/rest/v1` handler. 3 is isolated. 5 and 6 both rewrite `settleBuySession` + the webhook. 2 last: it is the biggest and it is blocked on a node change.)

**Share one change:**
- **{1, 3, 7}** — one edit to the `/rest/v1` block: write-denylist for `wallets.balance`, `REST_READONLY_TABLES`, drop `card_transactions` from `ALLOWED_TABLES`.
- **{5, 6}** — both rewrite `settleBuySession` + `handleStripeWebhook`; do them together.
- **{2, 5}** — both add `requireJWTUser` to a Stripe handler and use the atomic claim; share the claim snippet.
- **{4}** — standalone: `config.ts` + `checkApiKey` + the test helper + `Bun.serve` hostname.

**Existing tests that encode the vulnerabilities and must be updated inside the fix PR:**
- `tests/api/wallet.test.ts:25-73` — anonymous `POST /rest/v1/wallets` with `balance: 1000` expects **201 and balance 1000** (:41-46). Must become 403, and the file needs a JWT (or the OPEN profile) for its GET/PATCH cases.
- `tests/e2e/full-flow.test.ts:38-78` — same minting, plus anonymous `/api/transfer` with `userId` in the body (:93-105) — P1-1.
- `tests/api/hsmcpay-sell-disabled.test.ts:84-96` — authenticated `POST /rest/v1/wallets {balance: 500}` expects 201; becomes 403 (re-seed without `balance`, or assert 403 + balance 0). Also `:105-145` expect **410** for an anonymous payout — becomes **401** if the auth check goes in front of the kill switch (recommended).
- `tests/api/stripe-settlement.test.ts:76-88` and `tests/api/stripe.test.ts:119-138` — same 410 → 401.
- `tests/api/treasury.test.ts:50-59` and `tests/api/stripe-settlement.test.ts:135-145` — anonymous `POST /rest/v1/treasury_transactions` seeding; needs a JWT once anonymous REST is gone.
- `tests/helpers/api-server.ts:37-52` — must set `HSMC_ALLOW_ANONYMOUS: "true"`, or every existing test 401s on every non-public route.
- `tests/api/health.test.ts:30` — asserts `auth_mode === "dev"`; keep that label.
- **Stay green as positive controls:** `tests/card-issuance.test.ts:79-87` (owner `GET /cardholders/:id`) and `:118-126` (owner `GET /cards/:id`).

**For the lead:**
1. **Node RPC gap blocks half of item 2** — `handlers.rs:98-121` cannot return amount/to_address for a confirmed tx. Either a rust-node change (return the tx body, or a `/tx/:hash/detail`) or the sell flow stays off permanently. Confirmations are computable today as `GET /info height − block_number`.
2. **`/stripe/checkout` has no auth and `HSMCPay.tsx` sends no `Authorization` header** — adding `requireJWTUser` to the buy path needs a one-line frontend change. It does not regress production: `/stripe/checkout` is already 401 there (router gate), so the buy flow is dead in production today.
3. **`transactions` is in `ALLOWED_TABLES` (:773) and REST-writable** — it must never become the deposit-verification source. Recommend adding it to `REST_READONLY_TABLES` in the same change (explorer only reads it; verify no SPA writer first).
4. `tests/security/` does not exist yet — the QA plan's suite is new work, not an edit.

---

## Addendum 2026-12-19 — money-path map (Payments Platform Engineer, read-only)

Findings from a full read-only map of every balance / ledger / payout path in `server/`, beyond
items 1–7 above. Same fix discipline: one change, one runtime test.

- **A8 `/api/transfer` cross-user IDOR** — `handleInternalTransfer` `api-server.ts:2434-2521` takes
  `userId` from the request body (`:2442`), never compares it with the JWT subject;
  `UPDATE wallets` `:2491-2494`. Any self-registered JWT can move another user's wallets given
  their IDs. Fix: bind `userId` to the JWT subject, reject a body `userId`.
- **A9 sell kill-switch incomplete** — in `handleStripeWebhook`, `payout.paid` `:2385-2400` and
  `payout.failed/canceled` `:2402-2418` are not behind `HSMCPAY_SELL_ENABLED`; they still flip
  `payment_sessions` and `treasury_transactions`. Add the flag check there.
- **A10 dev-mode marker bug** — `config.ts:149`: a real `HSMC_API_KEY` does not close dev mode while
  `HSMC_API_KEY_AUTOGENERATED=true` stays in `.env`. Covered by item 4 (drop the marker terms).
- **A11 `/auth/register` is public and unverified** — `PUBLIC_PATHS:629`, mints a JWT at
  `:3408-3460` with no email check or invite. Every "JWT required" gate is self-service; money
  routes need ownership / role checks, not just authentication.
- **A12 `/stripe/create-payment-intent`** `:1695-1765` creates orphan PaymentIntents (no session
  row, no ledger row); body-supplied `idempotency_key` `:1713`.
- **A13 mining-server mints HSMC** — `server/mining-server.ts:543-573` credits +50 HSMC to any
  address (`:560-563`); the WS gate `checkApiKey` passes when `MINING_API_KEY` is unset (`:106`);
  `mining.authorize` accepts any address (`:838-859`); `DB_PATH` hardcoded
  `/home/team/shared/hsmc.db` (`:69`).
- **A14 card authorization approves unknown cards** — `issuing_authorization.request`
  `:2253-2303` returns `approved:true` when the card is not found locally (`:2263-2266`).
- **A15 REST-writable tables beyond item 7** — `treasury_transactions`, `stakes`, `staking_pools`,
  `liquidity_pools`, `lp_positions`, `referral_uses`, `referral_codes`, `payment_links`,
  `internal_transfers`, `transactions`, `blocks`, `network_stats`, `platform_config`. Full table
  with line numbers in the delegation report (session `be5f5158-2582-4f5c-ace1-5056d1c2df98`).
- **A16 `/stripe/payout/webhook` not in PUBLIC_PATHS** — Stripe's own POST gets 401 in production
  (`:1610` region). Add to `PUBLIC_PATHS` when the sell flow is ever enabled.
- **A17 `GET /treasury/transactions`** `:2645-2674` returns all ledger rows (other users' `user_id`)
  to any JWT; needs an admin/owner role check.
