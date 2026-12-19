/// bridge.rs — Multi-chain relay: BSC / ETH / Polygon / Solana / XMR / BTC
/// Full implementation: relayer queue, bridge status tracking,
/// mint proof verification, fee vault, nonce replay protection

use axum::{extract::{State, Path}, Json};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::{sync::Arc, collections::HashMap};
use tracing::{info, warn};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use crate::server::AppState;

// ═══════════════════════════════════════════════════════════════════
// BRIDGE KILL-SWITCH — HSMC_BRIDGE_ENABLED, default false
// ═══════════════════════════════════════════════════════════════════
//
// Same pattern as PR #26 (HSMCPAY_SELL_ENABLED / TREASURY_BUYBACK_ENABLED):
// no wHSMC contract is deployed on any chain (contracts/deployments/ does not
// exist) and the node cannot observe an on-chain deposit. While the flag is
// off, every route that would create a lock or a mint intent is refused with
// 410 and nothing is written; the read routes report only zeros and empty
// lists, with no contract address, hash, volume or proof.

pub const BRIDGE_DISABLED_MESSAGE: &str =
    "Bridge is disabled: no wHSMC contract is deployed on any chain and the node does not verify on-chain deposits, so no HSMC can be locked and no wHSMC can be minted. Nothing was locked, queued or minted.";

/// `HSMC_BRIDGE_ENABLED=true` turns the bridge on; unset or anything else = off.
fn bridge_enabled_from(value: Option<&str>) -> bool {
    value == Some("true")
}

pub fn bridge_enabled() -> bool {
    bridge_enabled_from(std::env::var("HSMC_BRIDGE_ENABLED").ok().as_deref())
}

/// The body of every 410 answer while the bridge is disabled.
pub fn bridge_disabled_body() -> serde_json::Value {
    serde_json::json!({
        "ok": false,
        "error": BRIDGE_DISABLED_MESSAGE,
        "status": "bridge_disabled",
        "code": "hsmc_bridge_disabled",
        "deployed": false,
    })
}

/// 410 Gone — the bridge is off.
pub fn bridge_disabled_response() -> Response {
    (StatusCode::GONE, Json(bridge_disabled_body())).into_response()
}

// ═══════════════════════════════════════════════════════════════════
// TYPES
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum DestChain {
    Bsc,
    Eth,
    Polygon,
    Solana,
    Xmr,   // Monero atomic swap
    Btc,   // Bitcoin atomic swap (HTLC)
}

impl DestChain {
    pub fn chain_id(&self) -> Option<u64> {
        match self {
            Self::Bsc     => Some(56),
            Self::Eth     => Some(1),
            Self::Polygon => Some(137),
            Self::Solana  => None, // not EVM
            Self::Xmr     => None,
            Self::Btc     => None,
        }
    }

    pub fn is_evm(&self) -> bool {
        matches!(self, Self::Bsc | Self::Eth | Self::Polygon)
    }

    /// No wHSMC contract exists on any chain — `contracts/deployments/` is
    /// empty and nothing was ever deployed. There is no address to report.
    pub fn deployed(&self) -> bool {
        false
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Bsc     => "BSC",
            Self::Eth     => "Ethereum",
            Self::Polygon => "Polygon",
            Self::Solana  => "Solana",
            Self::Xmr     => "Monero",
            Self::Btc     => "Bitcoin",
        }
    }

    /// Bridge fee in basis points (0.3% = 30 bps for EVM, 0.5% for atomic swaps)
    pub fn fee_bps(&self) -> u64 {
        match self {
            Self::Bsc | Self::Eth | Self::Polygon => 30,
            Self::Solana                           => 40,
            Self::Xmr | Self::Btc                 => 50,
        }
    }

    /// Minimum bridge amount in HSMC units (8 decimals)
    pub fn min_amount(&self) -> u64 {
        match self {
            Self::Bsc | Self::Eth | Self::Polygon => 100_000_000,   // 1 HSMC
            Self::Solana                           => 500_000_000,   // 5 HSMC
            Self::Xmr | Self::Btc                 => 1_000_000_000, // 10 HSMC
        }
    }

    /// Estimated relay time in seconds
    pub fn relay_time_secs(&self) -> u64 {
        match self {
            Self::Bsc     => 30,
            Self::Eth     => 180,
            Self::Polygon => 20,
            Self::Solana  => 10,
            Self::Xmr     => 600,
            Self::Btc     => 3600,
        }
    }

    pub fn confirmations_required(&self) -> u32 {
        match self {
            Self::Bsc | Self::Polygon => 15,
            Self::Eth                 => 35,
            Self::Solana              => 32,
            Self::Xmr                 => 10,
            Self::Btc                 => 6,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BridgeLockRequest {
    pub from_address: String,
    pub dest_address: String,
    pub dest_chain: DestChain,
    /// Amount in HSMC atomic units (1 HSMC = 100_000_000 units)
    pub amount: u64,
    /// Optional: ring signature proving ownership of from_address
    pub ring_signature: Option<String>,
    /// Anti-replay nonce (Unix timestamp or sequential counter)
    pub nonce: Option<u64>,
    /// Optional HTLC preimage hash for atomic swaps (BTC/XMR)
    pub htlc_hash: Option<String>,
    /// Refund address in case of failed relay
    pub refund_address: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BridgeLockResponse {
    pub ok: bool,
    pub lock_id: String,
    pub mainnet_tx_hash: String,
    pub dest_chain: String,
    pub dest_chain_id: Option<u64>,
    /// Always false: no wHSMC contract is deployed on any chain.
    pub deployed: bool,
    /// ABI-encoded calldata for wHSMC.mint(to, amount, txHash) — EVM only
    pub mint_calldata: Option<String>,
    /// Solana SPL instruction data (base64) — Solana only
    pub spl_instruction: Option<String>,
    /// HTLC script — BTC/XMR atomic swaps
    pub htlc_script: Option<String>,
    pub amount_gross: u64,
    pub bridge_fee_units: u64,
    pub amount_net: u64,
    /// Amount in 18-decimal EVM units
    pub evm_amount: Option<String>,
    pub relay_time_secs: u64,
    pub confirmations_required: u32,
    pub expires_at: i64,
    pub mint_proof_hash: String,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RelayQueueEntry {
    pub lock_id: String,
    pub mainnet_tx_hash: String,
    pub dest_chain: DestChain,
    pub dest_address: String,
    pub amount_net: u64,
    pub mint_calldata: Option<String>,
    pub status: RelayStatus,
    pub created_at: i64,
    pub relay_attempts: u32,
    pub last_attempt_at: Option<i64>,
    pub dest_tx_hash: Option<String>,
    pub error_log: Vec<String>,
    pub mint_proof_hash: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RelayStatus {
    Queued,
    Pending,
    Confirming,
    Completed,
    Failed,
    Refunded,
    Expired,
}

impl std::fmt::Display for RelayStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Queued     => "queued",
            Self::Pending    => "pending",
            Self::Confirming => "confirming",
            Self::Completed  => "completed",
            Self::Failed     => "failed",
            Self::Refunded   => "refunded",
            Self::Expired    => "expired",
        };
        write!(f, "{}", s)
    }
}

// ═══════════════════════════════════════════════════════════════════
// BRIDGE STATE (held inside AppState)
// ═══════════════════════════════════════════════════════════════════

pub struct BridgeState {
    pub relay_queue: Vec<RelayQueueEntry>,
    pub used_nonces: HashMap<String, u64>,     // address → last nonce
    pub fee_vault: FeeVault,
    pub stats: HashMap<DestChain, BridgeChainStats>,
}

impl Default for BridgeState {
    fn default() -> Self {
        let mut stats = HashMap::new();
        for chain in [DestChain::Bsc, DestChain::Eth, DestChain::Polygon,
                      DestChain::Solana, DestChain::Xmr, DestChain::Btc] {
            stats.insert(chain, BridgeChainStats::default());
        }
        Self {
            relay_queue: Vec::new(),
            used_nonces: HashMap::new(),
            fee_vault: FeeVault::default(),
            stats,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct FeeVault {
    pub total_collected_units: u64,
    pub total_collected_hsmc: f64,
    pub withdrawable_units: u64,
    pub last_withdrawal_at: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct BridgeChainStats {
    pub total_locked_units: u64,
    pub total_minted_units: u64,
    pub total_relayed_count: u64,
    pub failed_count: u64,
    pub avg_relay_time_secs: f64,
    pub fees_collected_units: u64,
    pub last_relay_at: Option<i64>,
    pub is_online: bool,
    pub tvl_hsmc: f64,
}

// ═══════════════════════════════════════════════════════════════════
// HANDLERS
// ═══════════════════════════════════════════════════════════════════

/// POST /bridge/lock — lock HSMC, enqueue relay, return mint calldata
///
/// Refused with 410 while HSMC_BRIDGE_ENABLED is off (the default): the
/// implementation below is kept behind the flag for the day a real wHSMC
/// deployment and an on-chain deposit verifier exist.
pub async fn bridge_lock(
    State(state): State<Arc<AppState>>,
    Json(req): Json<BridgeLockRequest>,
) -> Response {
    if !bridge_enabled() {
        warn!("Bridge lock refused — bridge disabled (HSMC_BRIDGE_ENABLED is not \"true\"). Nothing was locked, queued or minted.");
        return bridge_disabled_response();
    }
    bridge_lock_enabled(state, req).await.into_response()
}

async fn bridge_lock_enabled(
    state: Arc<AppState>,
    req: BridgeLockRequest,
) -> Json<BridgeLockResponse> {
    let now = chrono::Utc::now().timestamp();
    let expires_at = now + 3600; // 1h window

    // ── Validation ──────────────────────────────────────────────────
    if req.from_address.is_empty() || req.dest_address.is_empty() {
        return bridge_err("from_address and dest_address required");
    }
    if req.amount < req.dest_chain.min_amount() {
        return bridge_err(&format!(
            "Minimum bridge amount for {}: {} HSMC units ({})",
            req.dest_chain.name(),
            req.dest_chain.min_amount(),
            req.dest_chain.min_amount() as f64 / 1e8
        ));
    }
    if req.dest_chain == DestChain::Btc || req.dest_chain == DestChain::Xmr {
        if req.htlc_hash.is_none() {
            return bridge_err("htlc_hash required for BTC/XMR atomic swaps");
        }
    }

    // ── Nonce replay protection ──────────────────────────────────────
    let mut bridge = state.bridge.write().await;
    if let Some(nonce) = req.nonce {
        let last = bridge.used_nonces.get(&req.from_address).copied().unwrap_or(0);
        if nonce <= last {
            return bridge_err(&format!("Nonce replay detected: {} ≤ last {}", nonce, last));
        }
        bridge.used_nonces.insert(req.from_address.clone(), nonce);
    }

    // ── Fee calculation ──────────────────────────────────────────────
    let fee_bps      = req.dest_chain.fee_bps();
    let bridge_fee   = req.amount * fee_bps / 10_000;
    let net_amount   = req.amount - bridge_fee;

    // ── Lock transaction hash (deterministic) ───────────────────────
    let lock_id = uuid::Uuid::new_v4().to_string();
    let mainnet_tx_hash = compute_lock_hash(&req.from_address, &req.dest_address, req.amount, now);

    // ── Mint proof hash (for later verification) ─────────────────────
    let mint_proof_hash = compute_mint_proof(&mainnet_tx_hash, net_amount, &req.dest_address);

    // ── Chain-specific output encoding ───────────────────────────────
    let (mint_calldata, spl_instruction, htlc_script, evm_amount_str) = match req.dest_chain {
        DestChain::Bsc | DestChain::Eth | DestChain::Polygon => {
            let calldata = encode_evm_mint_calldata(&req.dest_address, net_amount, &mainnet_tx_hash);
            let evm_amt  = format!("{}", net_amount as u128 * 10u128.pow(10));
            (Some(calldata), None, None, Some(evm_amt))
        }
        DestChain::Solana => {
            let ix = encode_solana_mint_instruction(&req.dest_address, net_amount, &mainnet_tx_hash);
            (None, Some(ix), None, None)
        }
        DestChain::Btc => {
            let script = encode_btc_htlc(
                &req.dest_address,
                req.htlc_hash.as_deref().unwrap_or(""),
                net_amount,
                expires_at as u64,
            );
            (None, None, Some(script), None)
        }
        DestChain::Xmr => {
            let script = encode_xmr_atomic_swap(
                &req.dest_address,
                req.htlc_hash.as_deref().unwrap_or(""),
                net_amount,
            );
            (None, None, Some(script), None)
        }
    };

    // ── Enqueue relay ────────────────────────────────────────────────
    let entry = RelayQueueEntry {
        lock_id: lock_id.clone(),
        mainnet_tx_hash: mainnet_tx_hash.clone(),
        dest_chain: req.dest_chain,
        dest_address: req.dest_address.clone(),
        amount_net: net_amount,
        mint_calldata: mint_calldata.clone(),
        status: RelayStatus::Queued,
        created_at: now,
        relay_attempts: 0,
        last_attempt_at: None,
        dest_tx_hash: None,
        error_log: Vec::new(),
        mint_proof_hash: mint_proof_hash.clone(),
    };
    bridge.relay_queue.push(entry);

    // ── Update fee vault ─────────────────────────────────────────────
    bridge.fee_vault.total_collected_units += bridge_fee;
    bridge.fee_vault.total_collected_hsmc  += bridge_fee as f64 / 1e8;
    bridge.fee_vault.withdrawable_units    += bridge_fee;

    // ── Update per-chain stats ────────────────────────────────────────
    if let Some(stats) = bridge.stats.get_mut(&req.dest_chain) {
        stats.total_locked_units += req.amount;
        stats.fees_collected_units += bridge_fee;
        stats.tvl_hsmc = stats.total_locked_units as f64 / 1e8;
        stats.is_online = true;
    }

    info!(
        lock_id = %lock_id,
        from = %req.from_address,
        dest = %req.dest_address,
        chain = req.dest_chain.name(),
        gross = req.amount,
        fee = bridge_fee,
        net = net_amount,
        "Bridge lock initiated"
    );

    Json(BridgeLockResponse {
        ok: true,
        lock_id,
        mainnet_tx_hash,
        dest_chain: req.dest_chain.name().into(),
        dest_chain_id: req.dest_chain.chain_id(),
        deployed: req.dest_chain.deployed(),
        mint_calldata,
        spl_instruction,
        htlc_script,
        amount_gross: req.amount,
        bridge_fee_units: bridge_fee,
        amount_net: net_amount,
        evm_amount: evm_amount_str,
        relay_time_secs: req.dest_chain.relay_time_secs(),
        confirmations_required: req.dest_chain.confirmations_required(),
        expires_at,
        mint_proof_hash,
        error: None,
    })
}

/// GET /bridge/status/:lock_id — full relay status with proof
pub async fn bridge_status(
    State(state): State<Arc<AppState>>,
    Path(lock_id): Path<String>,
) -> Json<serde_json::Value> {
    let enabled = bridge_enabled();
    let bridge = state.bridge.read().await;
    Json(bridge_status_json(&bridge, &lock_id, enabled))
}

/// While the bridge is disabled no lock can exist, so the only honest answer
/// is "not found" with `deployed: false` — no hash is echoed.
fn bridge_status_json(bridge: &BridgeState, lock_id: &str, enabled: bool) -> serde_json::Value {
    if !enabled {
        return serde_json::json!({
            "found": false,
            "lock_id": lock_id,
            "bridge_enabled": false,
            "deployed": false,
            "error": "Lock not found",
            "note": "The bridge is disabled: no wHSMC contract is deployed and no HSMC was locked, so no lock exists.",
        });
    }
    match bridge.relay_queue.iter().find(|e| e.lock_id == lock_id || e.mainnet_tx_hash == lock_id) {
        Some(entry) => {
            let elapsed = chrono::Utc::now().timestamp() - entry.created_at;
            let eta_secs = entry.dest_chain.relay_time_secs().saturating_sub(elapsed as u64);
            serde_json::json!({
                "found": true,
                "lock_id": entry.lock_id,
                "mainnet_tx_hash": entry.mainnet_tx_hash,
                "dest_chain": entry.dest_chain.name(),
                "dest_address": entry.dest_address,
                "amount_net_units": entry.amount_net,
                "amount_net_hsmc": entry.amount_net as f64 / 1e8,
                "status": entry.status.to_string(),
                "relay_attempts": entry.relay_attempts,
                "created_at": entry.created_at,
                "last_attempt_at": entry.last_attempt_at,
                "dest_tx_hash": entry.dest_tx_hash,
                "mint_proof_hash": entry.mint_proof_hash,
                "error_log": entry.error_log,
                "eta_secs": if entry.status == RelayStatus::Completed { 0 } else { eta_secs },
                "elapsed_secs": elapsed,
                "deployed": entry.dest_chain.deployed(),
            })
        }
        None => serde_json::json!({
            "found": false,
            "error": "Lock not found",
            "lock_id": lock_id,
            "note": "No lock with this id exists on this node.",
        }),
    }
}

/// GET /bridge/stats — per-chain TVL, relay counts, fee vault summary
pub async fn bridge_stats(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let enabled = bridge_enabled();
    let bridge = state.bridge.read().await;
    Json(bridge_stats_json(&bridge, enabled))
}

/// While the bridge is disabled this reports only zeros and empty lists:
/// no contract address, no invented volume, no invented success rate.
fn bridge_stats_json(bridge: &BridgeState, enabled: bool) -> serde_json::Value {
    // While disabled, read from an empty state: zeros and empty lists only.
    let empty_state = BridgeState::default();
    let b: &BridgeState = if enabled { bridge } else { &empty_state };

    let queue_size   = b.relay_queue.len();
    let pending      = b.relay_queue.iter().filter(|e| e.status == RelayStatus::Pending || e.status == RelayStatus::Queued).count();
    let completed    = b.relay_queue.iter().filter(|e| e.status == RelayStatus::Completed).count();
    let failed       = b.relay_queue.iter().filter(|e| e.status == RelayStatus::Failed).count();
    let total_locked: u64 = b.stats.values().map(|s| s.total_locked_units).sum();

    let chains: Vec<serde_json::Value> = [
        DestChain::Bsc, DestChain::Eth, DestChain::Polygon,
        DestChain::Solana, DestChain::Xmr, DestChain::Btc,
    ].iter().map(|chain| {
        let stats = b.stats.get(chain).cloned().unwrap_or_default();
        serde_json::json!({
            "chain": chain.name(),
            "chain_id": chain.chain_id(),
            "deployed": chain.deployed(),
            "fee_bps": chain.fee_bps(),
            "min_bridge_hsmc": chain.min_amount() as f64 / 1e8,
            "relay_time_secs": chain.relay_time_secs(),
            "confirmations": chain.confirmations_required(),
            "is_evm": chain.is_evm(),
            "stats": {
                "total_locked_hsmc": stats.total_locked_units as f64 / 1e8,
                "total_minted_hsmc": stats.total_minted_units as f64 / 1e8,
                "total_relayed": stats.total_relayed_count,
                "failed": stats.failed_count,
                "fees_collected_hsmc": stats.fees_collected_units as f64 / 1e8,
                "tvl_hsmc": stats.tvl_hsmc,
                "is_online": stats.is_online,
                "last_relay_at": stats.last_relay_at,
            }
        })
    }).collect();

    serde_json::json!({
        "bridge_enabled": enabled,
        "deployed": false,
        "relay_queue_size": queue_size,
        "pending_relays": pending,
        "completed_relays": completed,
        "failed_relays": failed,
        "success_rate_pct": if completed + failed > 0 {
            serde_json::json!(completed as f64 / (completed + failed) as f64 * 100.0)
        } else {
            serde_json::Value::Null
        },
        "total_locked_hsmc": total_locked as f64 / 1e8,
        "fee_vault": {
            "total_collected_hsmc": b.fee_vault.total_collected_hsmc,
            "withdrawable_units": b.fee_vault.withdrawable_units,
        },
        "supported_chains": chains,
    })
}

/// POST /bridge/verify-proof — verify a mint proof is authentic
pub async fn verify_mint_proof(
    State(state): State<Arc<AppState>>,
    Json(req): Json<MintProofRequest>,
) -> Json<serde_json::Value> {
    let enabled = bridge_enabled();
    let bridge = state.bridge.read().await;
    Json(verify_proof_json(&bridge, &req, enabled))
}

/// While the bridge is disabled there is no proof to verify: `valid: false`,
/// no expected proof, no hash.
fn verify_proof_json(bridge: &BridgeState, req: &MintProofRequest, enabled: bool) -> serde_json::Value {
    if !enabled {
        return serde_json::json!({
            "valid": false,
            "bridge_enabled": false,
            "deployed": false,
            "lock_id": req.lock_id,
            "error": "Bridge is disabled: no wHSMC contract is deployed and no mint proof exists to verify.",
        });
    }

    // Find relay entry by lock_id or mainnet_tx_hash
    let entry = bridge.relay_queue.iter().find(|e|
        e.lock_id == req.lock_id || e.mainnet_tx_hash == req.mainnet_tx_hash.as_deref().unwrap_or("")
    );

    match entry {
        Some(e) => {
            // Recompute proof
            let expected_proof = compute_mint_proof(&e.mainnet_tx_hash, e.amount_net, &e.dest_address);
            let proof_valid = expected_proof == req.mint_proof_hash;

            serde_json::json!({
                "valid": proof_valid,
                "lock_id": e.lock_id,
                "mainnet_tx_hash": e.mainnet_tx_hash,
                "relay_status": e.status.to_string(),
                "amount_net_hsmc": e.amount_net as f64 / 1e8,
                "dest_address": e.dest_address,
                "dest_chain": e.dest_chain.name(),
                "provided_proof": req.mint_proof_hash,
                "expected_proof": if proof_valid { req.mint_proof_hash.clone() } else { expected_proof },
            })
        }
        None => serde_json::json!({
            "valid": false,
            "error": "Lock not found. Proof cannot be verified.",
            "lock_id": req.lock_id,
        }),
    }
}

/// GET /bridge/relay-queue — internal monitoring of pending relays
pub async fn get_relay_queue(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let enabled = bridge_enabled();
    let bridge = state.bridge.read().await;
    let now = chrono::Utc::now().timestamp();
    Json(relay_queue_json(&bridge, now, enabled))
}

fn relay_queue_json(bridge: &BridgeState, now: i64, enabled: bool) -> serde_json::Value {
    if !enabled {
        return serde_json::json!({
            "bridge_enabled": false,
            "deployed": false,
            "count": 0,
            "queue": [],
        });
    }
    let queue: Vec<serde_json::Value> = bridge.relay_queue.iter()
        .filter(|e| e.status != RelayStatus::Completed && e.status != RelayStatus::Expired)
        .map(|e| serde_json::json!({
            "lock_id": e.lock_id,
            "dest_chain": e.dest_chain.name(),
            "dest_address": format!("{}...{}", &e.dest_address[..8.min(e.dest_address.len())], &e.dest_address[e.dest_address.len().saturating_sub(6)..]),
            "amount_hsmc": e.amount_net as f64 / 1e8,
            "status": e.status.to_string(),
            "age_secs": now - e.created_at,
            "attempts": e.relay_attempts,
            "has_errors": !e.error_log.is_empty(),
        }))
        .collect();
    serde_json::json!({ "bridge_enabled": true, "count": queue.len(), "queue": queue })
}

// ═══════════════════════════════════════════════════════════════════
// ENCODING HELPERS
// ═══════════════════════════════════════════════════════════════════

/// ABI encode wHSMC.mint(address to, uint256 amount, bytes32 mainnetTxHash)
/// Function selector = keccak256("mint(address,uint256,bytes32)")[0..4] = 0x40c10f19
fn encode_evm_mint_calldata(to: &str, amount: u64, mainnet_tx: &str) -> String {
    let selector    = "40c10f19";
    let addr_clean  = to.trim_start_matches("0x");
    let addr_padded = format!("{:0>64}", addr_clean);
    // 8-decimal → 18-decimal: multiply by 10^10
    let evm_amount  = amount as u128 * 10u128.pow(10);
    let amount_hex  = format!("{:064x}", evm_amount);
    let tx_clean    = mainnet_tx.trim_start_matches("0x");
    let tx_padded   = format!("{:0<64}", tx_clean);
    format!("0x{}{}{}{}", selector, addr_padded, amount_hex, tx_padded)
}

/// Solana SPL Token mint instruction (simplified base64-encoded mock — real impl uses borsh)
fn encode_solana_mint_instruction(to: &str, amount: u64, mainnet_tx: &str) -> String {
    let payload = format!("spl_mint:{}:{}:{}", to, amount, &mainnet_tx[..16.min(mainnet_tx.len())]);
    use std::fmt::Write;
    let mut hex = String::new();
    for b in payload.as_bytes() { write!(hex, "{:02x}", b).ok(); }
    // Return as base58-like encoded (simplified hex for now)
    base64_encode(payload.as_bytes())
}

fn base64_encode(data: &[u8]) -> String {
    // Manual base64 without external crate
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let v = (b0 << 16) | (b1 << 8) | b2;
        out.push(CHARS[((v >> 18) & 0x3f) as usize] as char);
        out.push(CHARS[((v >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 { out.push(CHARS[((v >> 6) & 0x3f) as usize] as char); } else { out.push('='); }
        if chunk.len() > 2 { out.push(CHARS[(v & 0x3f) as usize] as char); } else { out.push('='); }
    }
    out
}

/// Bitcoin HTLC script for atomic swap
/// OP_IF OP_SHA256 <hash> OP_EQUALVERIFY OP_DUP OP_HASH160 <dest_pubkey_hash> OP_EQUALVERIFY OP_CHECKSIG OP_ELSE <locktime> OP_CHECKLOCKTIMEVERIFY OP_DROP OP_DUP OP_HASH160 <refund_pubkey_hash> OP_EQUALVERIFY OP_CHECKSIG OP_ENDIF
fn encode_btc_htlc(dest_address: &str, htlc_hash: &str, amount: u64, locktime: u64) -> String {
    let dest_hash = sha2_hex(dest_address.as_bytes());
    format!(
        "OP_IF OP_SHA256 <{}> OP_EQUALVERIFY OP_DUP OP_HASH160 <{}> OP_EQUALVERIFY OP_CHECKSIG OP_ELSE {} OP_CHECKLOCKTIMEVERIFY OP_DROP OP_DUP OP_HASH160 <refund_placeholder> OP_EQUALVERIFY OP_CHECKSIG OP_ENDIF | amount:{} sats",
        htlc_hash,
        &dest_hash[..40],
        locktime,
        amount
    )
}

/// Monero atomic swap parameters (XMR side)
fn encode_xmr_atomic_swap(dest_address: &str, htlc_hash: &str, amount: u64) -> String {
    let lock_key = sha2_hex(format!("{}:{}", dest_address, htlc_hash).as_bytes());
    format!(
        "xmr_swap:lock_key={}&dest={}&amount_piconero={}&protocol=COMIT_XMR_ATOMIC_SWAP_v1",
        &lock_key[..32],
        &dest_address[..20.min(dest_address.len())],
        amount * 10u64.pow(4), // HSMC units → piconero ratio
    )
}

/// Compute deterministic lock transaction hash
fn compute_lock_hash(from: &str, dest: &str, amount: u64, timestamp: i64) -> String {
    let mut h = Sha256::new();
    h.update(b"HSMC_BRIDGE_LOCK_V2");
    h.update(from.as_bytes());
    h.update(dest.as_bytes());
    h.update(&amount.to_le_bytes());
    h.update(&timestamp.to_le_bytes());
    // Double-hash (Bitcoin-style)
    let first = h.finalize();
    let mut h2 = Sha256::new();
    h2.update(&first);
    format!("0x{}", hex::encode(h2.finalize()))
}

/// Compute mint proof hash — signed attestation that the lock is valid
fn compute_mint_proof(mainnet_tx: &str, amount: u64, dest: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"HSMC_MINT_PROOF_V2");
    h.update(mainnet_tx.as_bytes());
    h.update(&amount.to_le_bytes());
    h.update(dest.as_bytes());
    let first = h.finalize();
    let mut h2 = Sha256::new();
    h2.update(&first);
    format!("0x{}", hex::encode(h2.finalize()))
}

fn sha2_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex::encode(h.finalize())
}

fn bridge_err(msg: &str) -> Json<BridgeLockResponse> {
    Json(BridgeLockResponse {
        ok: false,
        lock_id: String::new(),
        mainnet_tx_hash: String::new(),
        dest_chain: String::new(),
        dest_chain_id: None,
        deployed: false,
        mint_calldata: None,
        spl_instruction: None,
        htlc_script: None,
        amount_gross: 0,
        bridge_fee_units: 0,
        amount_net: 0,
        evm_amount: None,
        relay_time_secs: 0,
        confirmations_required: 0,
        expires_at: 0,
        mint_proof_hash: String::new(),
        error: Some(msg.to_string()),
    })
}

// ═══════════════════════════════════════════════════════════════════
// REQUEST TYPES for governance / staking / bridge
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct MintProofRequest {
    pub lock_id: String,
    pub mainnet_tx_hash: Option<String>,
    pub mint_proof_hash: String,
}

// ═══════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_evm_calldata() {
        let cd = encode_evm_mint_calldata(
            "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045",
            1_000_000_000,
            "0xabcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890ab",
        );
        assert!(cd.starts_with("0x40c10f19"));
        assert_eq!(cd.len(), 2 + 8 + 64 + 64 + 64);
    }

    #[test]
    fn test_bridge_fee_bps() {
        let amount = 1_000_000_000u64; // 10 HSMC
        let fee = amount * DestChain::Bsc.fee_bps() / 10_000; // 0.3%
        assert_eq!(fee, 3_000_000);
        let xmr_fee = amount * DestChain::Xmr.fee_bps() / 10_000; // 0.5%
        assert_eq!(xmr_fee, 5_000_000);
    }

    #[test]
    fn test_mint_proof_deterministic() {
        let p1 = compute_mint_proof("0xabc", 1000, "0xdest");
        let p2 = compute_mint_proof("0xabc", 1000, "0xdest");
        assert_eq!(p1, p2);
        let p3 = compute_mint_proof("0xabc", 1001, "0xdest");
        assert_ne!(p1, p3);
    }

    #[test]
    fn test_all_chains_min_amount() {
        for chain in [DestChain::Bsc, DestChain::Eth, DestChain::Polygon,
                      DestChain::Solana, DestChain::Xmr, DestChain::Btc] {
            assert!(chain.min_amount() > 0, "{} min_amount must be > 0", chain.name());
            assert!(chain.fee_bps() > 0,   "{} fee_bps must be > 0", chain.name());
            assert!(chain.relay_time_secs() > 0);
        }
    }

    // ── Bridge kill-switch (HSMC_BRIDGE_ENABLED, default false) ─────────

    /// Collect every string in a JSON value (deep) so a whole response can be
    /// scanned for addresses, hashes or proofs.
    fn all_strings(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => for x in a { all_strings(x, out) },
            serde_json::Value::Object(m) => for x in m.values() { all_strings(x, out) },
            _ => {}
        }
    }

    /// While the bridge is off no response may carry an address or a hash.
    fn assert_no_onchain_refs(v: &serde_json::Value, what: &str) {
        let mut strings = Vec::new();
        all_strings(v, &mut strings);
        for s in &strings {
            assert!(!s.contains("0x"), "{what}: response carries an on-chain-looking value while the bridge is off: {s}");
        }
        // No 64-hex-char (32-byte) hash anywhere in the serialized response.
        let text = v.to_string();
        let mut run = 0usize;
        let mut longest = 0usize;
        for c in text.chars() {
            if c.is_ascii_hexdigit() { run += 1; longest = longest.max(run); } else { run = 0; }
        }
        assert!(longest < 64, "{what}: response carries a hash-shaped hex string while the bridge is off");
    }

    #[test]
    fn bridge_flag_defaults_to_off() {
        assert!(!bridge_enabled_from(None));
        assert!(!bridge_enabled_from(Some("")));
        assert!(!bridge_enabled_from(Some("false")));
        assert!(!bridge_enabled_from(Some("1")));
        assert!(!bridge_enabled_from(Some("TRUE")));
        assert!(bridge_enabled_from(Some("true")));
        // Unset in a normal test environment -> off (the default).
        if std::env::var("HSMC_BRIDGE_ENABLED").is_err() {
            assert!(!bridge_enabled(), "bridge must be off when HSMC_BRIDGE_ENABLED is not set");
        }
    }

    #[test]
    fn lock_is_refused_with_410_when_bridge_disabled() {
        let resp = bridge_disabled_response();
        assert_eq!(resp.status(), StatusCode::GONE);

        let body = bridge_disabled_body();
        assert_eq!(body["ok"].as_bool(), Some(false));
        assert_eq!(body["status"].as_str(), Some("bridge_disabled"));
        assert_eq!(body["code"].as_str(), Some("hsmc_bridge_disabled"));
        assert_eq!(body["deployed"].as_bool(), Some(false));
        let msg = body["error"].as_str().unwrap();
        assert!(msg.contains("disabled"));
        assert!(msg.contains("no wHSMC contract is deployed"));
        assert!(msg.contains("Nothing was locked"));
        // No lock id, no hash, no calldata is handed out.
        assert!(body.get("lock_id").is_none());
        assert!(body.get("mainnet_tx_hash").is_none());
        assert!(body.get("mint_calldata").is_none());
        assert_no_onchain_refs(&body, "lock 410 body");
    }

    #[test]
    fn read_routes_report_only_zeros_while_bridge_disabled() {
        let state = BridgeState::default();
        let stats = bridge_stats_json(&state, false);
        let status = bridge_status_json(&state, "lock-does-not-exist", false);
        let queue = relay_queue_json(&state, 0, false);
        let verify = verify_proof_json(
            &state,
            &MintProofRequest {
                lock_id: "lock-does-not-exist".into(),
                mainnet_tx_hash: None,
                mint_proof_hash: String::new(),
            },
            false,
        );

        for (name, v) in [("stats", &stats), ("status", &status), ("relay-queue", &queue), ("verify-proof", &verify)] {
            assert_no_onchain_refs(v, name);
        }

        // /bridge/stats: zeros and empty, deployed false, no contract field.
        assert_eq!(stats["bridge_enabled"].as_bool(), Some(false));
        assert_eq!(stats["deployed"].as_bool(), Some(false));
        assert_eq!(stats["relay_queue_size"].as_u64(), Some(0));
        assert_eq!(stats["pending_relays"].as_u64(), Some(0));
        assert_eq!(stats["completed_relays"].as_u64(), Some(0));
        assert_eq!(stats["failed_relays"].as_u64(), Some(0));
        assert!(stats["success_rate_pct"].is_null(), "success rate must not be invented");
        assert_eq!(stats["total_locked_hsmc"].as_f64(), Some(0.0));
        assert_eq!(stats["fee_vault"]["total_collected_hsmc"].as_f64(), Some(0.0));
        assert_eq!(stats["fee_vault"]["withdrawable_units"].as_u64(), Some(0));
        assert!(stats["fee_vault"].get("vault_address").is_none());
        let chains = stats["supported_chains"].as_array().unwrap();
        assert_eq!(chains.len(), 6);
        for c in chains {
            assert_eq!(c["deployed"].as_bool(), Some(false));
            assert!(c.get("contract").is_none(), "no contract address may be reported");
            assert_eq!(c["stats"]["total_locked_hsmc"].as_f64(), Some(0.0));
            assert_eq!(c["stats"]["total_minted_hsmc"].as_f64(), Some(0.0));
            assert_eq!(c["stats"]["total_relayed"].as_u64(), Some(0));
            assert_eq!(c["stats"]["tvl_hsmc"].as_f64(), Some(0.0));
            assert_eq!(c["stats"]["is_online"].as_bool(), Some(false));
        }

        // /bridge/status: not found, nothing invented.
        assert_eq!(status["found"].as_bool(), Some(false));
        assert_eq!(status["deployed"].as_bool(), Some(false));
        assert!(status.get("mainnet_tx_hash").is_none());
        assert!(status.get("mint_proof_hash").is_none());

        // /bridge/verify-proof: no proof, no expected proof.
        assert_eq!(verify["valid"].as_bool(), Some(false));
        assert!(verify.get("expected_proof").is_none());
        assert!(verify.get("provided_proof").is_none());

        // /bridge/relay-queue: empty.
        assert_eq!(queue["count"].as_u64(), Some(0));
        assert_eq!(queue["queue"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn source_has_no_fabricated_addresses_and_gates_the_lock() {
        let src = include_str!("bridge.rs");

        // The three third-party addresses that used to be returned as "wHSMC",
        // plus the other fabricated contract literals. Split so this guard's
        // own text never contains them.
        let forbidden = [
            concat!("0xA193E42526F1FEA8", "C99AF609dcEabf30C1c29fAA"),
            concat!("0x4d224452801ACEd8", "B2F0aebE155379bb5D594381"),
            concat!("0x0d500B1d8E8eF31", "E21C99d1Db9A6444d3ADf1270"),
            concat!("0xFee", "Vault"),
            concat!("wHSMCToken", "MintAddress"),
            concat!("atomic_swap", "_contract_xmr"),
            concat!("htlc_contract", "_btc"),
            concat!("whsmc", "_contract"),
        ];
        for bad in forbidden {
            assert!(!src.contains(bad), "bridge.rs must not contain a fabricated address/helper: {bad}");
        }

        // The flag and the honest 410 exist...
        assert!(src.contains("HSMC_BRIDGE_ENABLED"));
        assert!(src.contains("hsmc_bridge_disabled"));
        // ...and bridge_lock checks the flag before touching any bridge state.
        let lock_fn_start = src.find("pub async fn bridge_lock(").expect("bridge_lock handler present");
        let lock_fn = &src[lock_fn_start..];
        let gate = lock_fn.find("if !bridge_enabled()").expect("bridge_lock must check bridge_enabled()");
        let state_write = lock_fn.find("state.bridge.write()").expect("bridge_lock_enabled writes bridge state");
        assert!(gate < state_write, "the HSMC_BRIDGE_ENABLED gate must come before any bridge state change");
        assert!(lock_fn.contains("bridge_disabled_response()"), "the gate must return the 410 response");
    }
}
