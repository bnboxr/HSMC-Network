# Owner decisions — consolidated memo (2026-12-19)

Compiled by Crypto Researcher & Analyst (read-only) from HANDOFF §8, docs/ECOSYSTEM.md §6,
the Android audit (HANDOFF §3.7) and the money-P0 fix spec. Every fact cites the code or doc it
comes from. Owner-paid walls are marked **[owner pays]** — the team cannot clear them.

## A. Money & treasury

**D1. Treasury: on-chain contract or withdraw the public promise?**
Today: treasury = `SUM(fee_hsmc)` over local SQLite (`api-server.ts:2605-2607`); buyback 410
(`:2596-2603`), sell 410 (`:1334-1341`); no treasury contract exists. Rec: withdraw the claim
until a contract and real on-chain transactions exist. Blocks: every public treasury/burn claim.

**D2. Who holds the Stripe account and its keys?**
Today: no Stripe keys in any environment; account balance 0 / 0 / zero transactions; no entity
named in the repo. Rec: owner confirms the account holder and who rotates the keys.

**D3. Stripe test-mode keys for HSMCPay.**
Today: fail-closed 503 without keys (`config.ts:151-156`); sell/buyback off; no refunds/disputes.
Rec: test-mode keys + test webhook secret only; run end-to-end in test mode after the money-P0
fixes; never live keys before D1/D11. Blocks: verifying any money-path fix at runtime.

## B. Public claims & domain

**D4. Privacy wording: approve "roadmap, not delivered" or veto?**
Listings already carry it; `WhitepaperPage.tsx:53-57` still claims RingCT v2, Dandelion++,
ECDSA P-256; the team site landing page still says "Monero-grade privacy", post-quantum,
native stablecoins, ZK rollup, 10-chain bridge, hardware wallet. Rec: approve honest wording and
fix those pages before publishing. Blocks: publishing the site, any listing.

**D5. Other public claims sweep.**
`WhitepaperPage.tsx:27-32` marks "Testnet alpha" done; `coinmarketcap.json:7` says Stratum V2 and
"AMM bridge to BSC/ETH/Polygon"; `:42-44` has Trail of Bits / Certik audit URLs; `contracts/README.md`
ticks audit. Rec: one sweep; `ECOSYSTEM.md` §5 is the list of forbidden claims.

**D6. Domain: register `hsmc.network`? Who is the registrant?** **[owner pays]**
Today: not registered; all public URLs TBD; Android `API_BASE_URL` and `.env.example` point at the
dev host; `legal/LEGAL_NOTICE.md:16` has `[CONTACT EMAIL]`. Rec: register + supply registrant
data and a contact email. Blocks: every public URL, listings, APK production API URL.

## C. Android

**D7. Which app ships: `android-native/` or `mobile/`?**
Rec: `android-native/` only; archive `mobile/` (fake crypto, fabricated tx hashes, fake biometric
and hardware-wallet screens). Blocks: any Android release.

**D8. How does the app reach the node, and who signs transactions?**
Today: `/node-proxy` only; the node validator checks hex format only (`validator.rs:502-512`) —
nothing on device signs anything the chain verifies. Rec: via API server, sign on device, but
"Send" is honest only once consensus verifies signatures (D16).

**D9. Android release: keystore, targetSdk, Play account, embedded API key.** **[Play Console: owner pays]**
Today: `targetSdk = 34` (`build.gradle.kts:25`); no `signingConfig`; never built in release;
`applicationId = "com.hsmc.wallet"` (`:23`); `HSMC_API_KEY` compiled into `BuildConfig`
(`:12-16,35`, `android.yml:33,84`). Rec: owner owns keystore and Play account; bump to 35; do not
embed the operator key (runtime entry in Settings).

## D. Company, legal, compliance

**D10. Legal entity and jurisdiction.** No entity, licence, team or launch date in the repo;
`coinmarketcap.json:32` names "Ifrim George (OXR.org)" as founder, `coingecko.json:23` says
"Romania (founder jurisdiction)" — unconfirmed. Rec: owner states the entity (or "no entity, sole
founder, Romania") and approves whether the founder name stays.

**D11. Regulatory regime / licence for HSMCPay, compliance owner.** No licence or compliance role
anywhere. Rec: keep HSMCPay off and remove payment claims until a lawyer signs off.

**D12. Existing card/KYC rows: delete, migrate, keep? Who is the data controller (GDPR)?**
`cardholders`, `cards`, `payment_sessions` hold name, email, phone, DOB, `id_last4`; column
encryption optional (`PLAINTEXT:` fallback). Rec: owner confirms real or test data; purge what has
no lawful basis before the API is exposed.

**D13. Team: who are the real people?** Nothing in the repo; one name in `coinmarketcap.json:32`;
`MEXC_GATE_README.md:17` expects a KYC pack for "all 3 founders". Rec: real bios or omit.

**D14. External audit: order one?** **[owner pays]**
No audit exists; `contracts/README.md` ticks audit; `coinmarketcap.json:42-44` has placeholders;
exchanges reject without one. Rec: delete the audit fields now; order the audit after consensus
signature verification lands.

## E. Network, token, go-to-market

**D15. Mainnet launch date.** Genesis-only node, no peers, block producer ignores the 120 s target;
`WhitepaperPage.tsx:39-41` still shows "Q4 2025 Mainnet Launch". Rec: no public date until a
testnet actually runs.

**D16. Product priority: consensus or payments first?**
Rec: security P0s first (neither ships until they close), then consensus — payments cannot verify
a deposit until the node returns tx bodies.

**D17. Staking & governance: real rewards or test parameters?**
Rec: test parameters, labelled honestly. Blocks: staking page and APR claims.

**D18. Seed-node infrastructure: budget and timeline for 5+ regions.** **[owner pays]**
No seed nodes, no P2P in the node, no budget in the repo. Rec: approve spend after P2P lands;
2 testnet nodes first, then 5 mainnet.

**D19. wHSMC deployment: chain first, multisig, 5 bridge validators?**
Contracts written, never deployed (`contracts/deployments/` absent); `bridge.rs:43-52` returns
third-party addresses; `bridge_lock` fabricates the hash. Rec: no deployment before consensus +
audit; BSC first, 3-of-5 Safe, owner names the validators.

**D20. Listing strategy: which exchange first?** **[owner pays: $5–15k legal opinion, 100k–500k USDT marketing, $50k liquidity]**
Rec: defer everything; CoinGecko/CMC only after the domain and a real genesis.

**D21. Expansion of the acronym "HSMC".** Never expanded anywhere. Rec: "no expansion — HSMC is
the name".

## Lead flags (not owner decisions)

1. The money fix spec IS in the repo now: `docs/team/money-p0-fix-spec-2026-12-19.md` (PR #32,
   addendum PR #34) — the researcher read the shared working tree at `a093883`, before the merge.
2. Code comments `server/config.ts:164`, `api-server.ts:1329`, `:2592` say "owner decision
   2026-11-07" for the sell-off and buyback-off. Those were team PR #26 decisions; the owner was
   told and should be told they were the team's, not theirs.
3. `.env.example:9-15` is stale: documents a "SIMULATION MODE (`pi_sim_*`)" that no longer exists.
4. Listing copy still has false claims: `coinmarketcap.json:7` Stratum V2 + AMM bridge, `:42-44`
   audit URLs, `:32` founder name.
5. The team site dev landing page (`/home/team/shared/site/src/routes/index.tsx:33-38,58-63,73-77`)
   makes claims the repo's own docs call false. Rewrite before publishing.
6. Owner-paid walls: domain (D6), Play Console (D9), external audit (D14), listing fees (D20).
