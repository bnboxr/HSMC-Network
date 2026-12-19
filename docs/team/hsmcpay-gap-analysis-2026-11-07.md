# HSMCPay readiness — money-safety gap analysis

Date: 2026-11-07 · Reviewer: Payments Platform Engineer · Static review of `server/api-server.ts` @ main, `config.ts`, schema, `HSMCPay.tsx`, both Stripe test files, `contracts/`. Nothing executed (no Stripe credentials in this environment).

## What is genuinely real
- Stripe SDK with live/test detection; `paymentIntents.create` with idempotency key; `paymentIntents.retrieve` before crediting; `payouts.create`.
- **Webhook signature verification is real and fail-closed** in both handlers (raw body first, 503 without `STRIPE_WEBHOOK_SECRET`, 400 on bad signature).
- Replay protection on the buy webhook via `webhook_events` PK.
- Fixed fee table (`calculateHsmcFee`, `:948-964`) matches the ratified schedule **exactly** at every boundary ($6k/$10k/$50k/$1M, $1 floor).
- Treasury 40/25/20/15 arithmetic is implemented.
- Card funding uses `BEGIN IMMEDIATE` — the correct pattern exists in the codebase, settlement just doesn't use it.
- Stripe Elements on the client: card data never touches our servers.

## P0 — loses money or lets users mint it

1. **Balance minting via REST.** `wallets` is in `ALLOWED_TABLES` and owner-bound, but `balance` is **not** in `REST_BLOCKED_COLUMNS` → `POST /rest/v1/wallets {balance: 1e9}` mints balance. Combined with `token_metrics` being writable, a user sets the price and converts fake balance into a real Stripe payout. *Reproducible today without Stripe keys.*
2. **Sell never verifies the deposit, and never pays the user.** `tx_hash` is only checked for a `0x` prefix; `payouts.create` has no `destination`/Connect account, so the money lands in the platform's own bank account while the user's HSMC is burned from the DB.
3. **Buys credit one hardcoded account** (`user_id = "local-user"`), and `UPDATE wallets ... WHERE user_id = ?` credits **every** wallet row of that account.
4. **Double-payout race:** status check → `await` Stripe → debit, with no atomic claim and no payout idempotency key.
5. **Webhook marks the event processed before doing the work and returns 200 on failure** → a charged customer's credit is silently dropped and Stripe never retries.
6. **No refunds, no disputes, no chargebacks.** Stripe claws back fiat; the HSMC credit stays.
7. **The "publicly verifiable on-chain Treasury" does not exist.** Treasury is `SUM(fee_hsmc)` over a local table in token units while the retained money is USD in Stripe; `tx_hash` values are `"0x" + randomUUID()`, displayed to users as "Tx Ref". No treasury contract exists (`contracts/` has only WHSMC and BridgeMinter).
8. **Partial-settlement writes are not transactional** — four independent writes, no `UNIQUE(session_id)`.

## P1 — blocks launch
- `/stripe/payout/webhook` is not in `PUBLIC_PATHS` → Stripe's POST gets 401 in production, `payout.paid` never arrives.
- The SPA sends no `Authorization` header to `/stripe/checkout` and `/stripe/payout` → HSMCPay is dead under `NODE_ENV=production`.
- Sell is structurally broken: the UI sends a UUID where the backend expects a wallet address.
- Fees are ledgered in HSMC while the cash is USD; floats + `REAL` columns against an 8-decimal chain.
- `hsmcPrice = Math.max(price, 1)` silently floors at $1; empty `token_metrics` defaults to $1.
- The $1 tier charges $1 on a $1 purchase → the user pays and receives 0 HSMC, API still returns 200.
- No idempotency on settle; terminal session states can be overwritten; no PaymentIntent amount/currency/metadata match; no reconciliation; money tests are vacuous (settlement test seeds treasury via REST, so the fee logic is never exercised).

## Cannot be tested here
No `STRIPE_SECRET_KEY` / `STRIPE_WEBHOOK_SECRET` exist in this environment, so no PaymentIntent, no payout, and no valid webhook signature can be produced. Every money path is static analysis until test-mode keys are added.

## Lead decisions this forces
1. **Switch the sell/payout flow off** until deposit verification + Connect/KYC exist. As written it takes the user's HSMC and pays the platform's own bank.
2. **On-chain treasury**: build it, or withdraw the "publicly verifiable on-chain treasury / automatic buyback & burn" claim from every listing and page.
3. **Stripe test-mode keys** are needed in Secrets before any money-path fix can be verified.

## Branch note
`payments/p0-money-safety` (`fc054f1`) is **not** merged into main and is stale — the diff against main is +197/−601, i.e. merging it would delete newer work. Do not merge; cherry-pick specific fixes if any are still wanted.
