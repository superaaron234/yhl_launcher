//! Service metadata: landing page, health, and the signing public key.

use crate::error::AppResult;
use crate::state::AppState;
use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

/// Plain-text landing page, so a bare `GET /` is not a 404.
pub async fn root() -> &'static str {
    "YHLMC launcher backend. See /api/v1/health, /api/v1/packs and /api/v1/keys.\n"
}

/// Liveness plus a couple of counters, for monitoring.
pub async fn health(State(state): State<AppState>) -> AppResult<Json<Value>> {
    Ok(Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "packs": state.store.list().len(),
        "auth": state.ms.is_some(),
    })))
}

/// The Ed25519 key clients pin against. Rotating the key changes `key_id`.
pub async fn keys(State(state): State<AppState>) -> AppResult<Json<Value>> {
    Ok(Json(json!({
        "algorithm": "ed25519",
        "key_id": state.signer.key_id.clone(),
        "public_key": state.signer.public_hex(),
    })))
}
