//! Operator-only routes, guarded by `YHL_ADMIN_TOKEN`.

use crate::error::{AppError, AppResult};
use crate::state::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap};
use axum::Json;
use serde_json::{json, Value};

/// `POST /api/v1/admin/reload` — re-scan the packs directory after publishing.
pub async fn reload(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<Value>> {
    let expected = state
        .config
        .admin_token
        .clone()
        .ok_or_else(|| AppError::Unavailable("admin routes are disabled (set YHL_ADMIN_TOKEN)".into()))?;

    let presented = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or_default();

    if presented != expected {
        return Err(AppError::Unauthorized("bad admin token".into()));
    }

    let count = state
        .store
        .reload()
        .map_err(|error| AppError::Internal(error.to_string()))?;
    tracing::info!(packs = count, "packs reloaded");
    Ok(Json(json!({ "reloaded": count })))
}
