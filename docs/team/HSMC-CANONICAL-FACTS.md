# HSMC canonical facts — verified against code (2026-11-07)

Use these values everywhere: listings, website, whitepaper, docs, README, legal pages.
Each value cites the source of truth in `bnboxr/HSMC-Network`. If code and a document disagree,
the code wins and the document is wrong. Do not invent a value for anything marked TBD.

| Fact | Correct value | Source of truth |
|---|---|---|
| Consensus | Proof of Work, **SHA-256d** (double SHA-256, Bitcoin-compatible block hash) | `rust-node/hsmc-core/src/block.rs:678`, `transaction.rs:17` |
| Block time | **120 seconds** (2 minutes) target | `block.rs:45` `TARGET_BLOCK_TIME_SECS = 120` |
| Block reward | **50 HSMC** initially, halves every **210,000 blocks** | `block.rs:36,39` |
| Hard supply cap | **500,000,000 HSMC** (500M) | `block.rs:42` `MAX_SUPPLY = 500_000_000.0` |
| Effective mined supply | **~21,000,000 HSMC** (asymptote of the halving series: 50 × 210,000 × 2) | derived from `block.rs:36,39` |
| Premine | **0** — fair launch via PoW | `listings/*` (unchanged, accurate) |
| Chain ID | **8888** | `rust-node/hsmc-core/src/chain.rs:286` |
| Native decimals | **8** | `rust-node/hsmc-crypto/src/ringct.rs:79` (satoshis) |
| Source repository | **https://github.com/bnboxr/HSMC-Network** | linked repo |
| Token symbols | **HSMC** (native), **wHSMC** (EVM wrapper) | repo |

## Not yet true — do not claim as shipped

- **Privacy at consensus level**: RingCT / CLSAG / stealth-address libraries exist in
  `rust-node/hsmc-crypto`, but consensus does not verify the proofs and the wallet sends
  transparent transactions. Describe as roadmap, not as "secured by".
- **wHSMC contracts**: not deployed on any chain. Any contract address is TBD.
- **Mainnet**: genesis-only. No public network is running. Do not state a launch date.
- **Buyback & burn**: no on-chain mechanism; treasury buyback is not implemented.
- **Audits**: no third-party audit has been performed. Never list an audit URL.

## URLs

`hsmc.network` is **not registered** as of 2026-11-07. Until it is registered and serving:

- website / whitepaper / explorer / supply-API / market-API URLs → **TBD**
- do not link to `hsmc.network`, `explorer.hsmc.network`, `hsmc.network/api/...`
- do not link to `github.com/XMC-OXR/*` — that organisation is not ours
