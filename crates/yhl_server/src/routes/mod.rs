//! HTTP surface of the YHLMC launcher backend.

mod admin;
mod auth;
mod meta;
mod packs;
mod update;

use crate::error::AppError;
use crate::state::AppState;
use axum::routing::{get, post};
use axum::Router;

/// Build the full router.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(meta::root))
        .route("/api/v1/health", get(meta::health))
        .route("/api/v1/keys", get(meta::keys))
        .route("/api/v1/packs", get(packs::list))
        .route("/api/v1/packs/{id}", get(packs::detail))
        .route("/api/v1/packs/{id}/download", get(packs::download))
        .route("/api/v1/update", post(update::check))
        .route(
            "/api/v1/auth/microsoft/device-code",
            post(auth::start_device_code),
        )
        .route("/api/v1/auth/microsoft/poll", post(auth::poll_device_code))
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/admin/reload", post(admin::reload))
        .fallback(not_found)
        .with_state(state)
}

async fn not_found() -> AppError {
    AppError::NotFound("no such endpoint".into())
}
