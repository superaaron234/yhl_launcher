//! Microsoft sign-in: device-code start, polling, and the session check.

use crate::error::{AppError, AppResult};
use crate::oauth::PollOutcome;
use crate::session::{issue, now_unix, verify};
use crate::state::{AppState, DeviceFlow};
use axum::extract::State;
use axum::http::{header, HeaderMap};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

fn auth_unavailable() -> AppError {
    AppError::Unavailable(
        "Microsoft sign-in is not configured on this server (set YHL_MS_CLIENT_ID)".into(),
    )
}

/// Bearer token from `Authorization: Bearer …`.
fn bearer(headers: &HeaderMap) -> AppResult<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or_else(|| AppError::Unauthorized("missing `Authorization: Bearer …`".into()))
}

/// Eight random bytes as hex — the handle that stands in for the device code.
fn new_handle() -> String {
    let mut bytes = [0u8; 8];
    if getrandom::getrandom(&mut bytes).is_err() {
        // Fall back to the clock rather than failing the sign-in outright.
        let now = now_unix() as u64;
        bytes.copy_from_slice(&now.to_le_bytes());
    }
    hex::encode(bytes)
}

/// `POST /api/v1/auth/microsoft/device-code` — begin a sign-in.
///
/// The device code itself never reaches the client; it stays in this process,
/// keyed by the returned `handle`.
pub async fn start_device_code(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let ms = state.ms.clone().ok_or_else(auth_unavailable)?;
    let grant = ms
        .start_device_code()
        .await
        .map_err(|error| AppError::Internal(error.to_string()))?;

    let handle = new_handle();
    let flow = DeviceFlow::new(
        grant.device_code,
        grant.user_code.clone(),
        grant.verification_uri.clone(),
        grant.message.clone(),
        grant.interval,
        grant.expires_in,
    );
    state.flows.lock().unwrap().insert(handle.clone(), flow);

    Ok(Json(json!({
        "handle": handle,
        "user_code": grant.user_code,
        "verification_uri": grant.verification_uri,
        "message": grant.message,
        "expires_in": grant.expires_in,
        "interval": grant.interval,
    })))
}

#[derive(Debug, Deserialize)]
pub struct PollRequest {
    pub handle: String,
}

/// `POST /api/v1/auth/microsoft/poll` — one poll of the pending sign-in.
pub async fn poll_device_code(
    State(state): State<AppState>,
    Json(request): Json<PollRequest>,
) -> AppResult<Json<Value>> {
    let ms = state.ms.clone().ok_or_else(auth_unavailable)?;

    // Read (and advance) the flow's timing, then release the lock before the
    // network call — holding a std Mutex across `.await` would be a deadlock risk.
    let (device_code, expired, too_soon) = {
        let mut flows = state.flows.lock().unwrap();
        let flow = flows
            .get_mut(&request.handle)
            .ok_or_else(|| AppError::NotFound("unknown or finished sign-in".into()))?;
        if flow.expired() {
            (String::new(), true, false)
        } else if now_unix() < flow.next_poll_at {
            (String::new(), false, true)
        } else {
            flow.next_poll_at = now_unix() + flow.interval;
            (flow.device_code.clone(), false, false)
        }
    };

    if expired {
        state.flows.lock().unwrap().remove(&request.handle);
        return Ok(Json(json!({ "status": "expired" })));
    }
    if too_soon {
        return Err(AppError::TooManyRequests(
            "polling faster than the interval Microsoft asked for".into(),
        ));
    }

    match ms.poll(&device_code).await {
        Ok(PollOutcome::Complete(profile)) => {
            state.flows.lock().unwrap().remove(&request.handle);
            let token = issue(
                &state.signer,
                &profile.id,
                &profile.name,
                state.config.session_ttl_secs,
            );
            Ok(Json(json!({
                "status": "complete",
                "session": {
                    "token": token,
                    "expires_in": state.config.session_ttl_secs,
                },
                "profile": { "id": profile.id, "name": profile.name },
            })))
        }
        Ok(PollOutcome::Pending) => Ok(Json(json!({ "status": "pending" }))),
        Ok(PollOutcome::SlowDown) => {
            if let Some(flow) = state.flows.lock().unwrap().get_mut(&request.handle) {
                flow.interval += 5;
                flow.next_poll_at = now_unix() + flow.interval;
            }
            Ok(Json(json!({ "status": "slow_down" })))
        }
        Ok(PollOutcome::Expired) => {
            state.flows.lock().unwrap().remove(&request.handle);
            Ok(Json(json!({ "status": "expired" })))
        }
        Err(error) => Err(AppError::Internal(error.to_string())),
    }
}

/// `GET /api/v1/auth/me` — who does this session token belong to?
pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<Value>> {
    let claims = verify(&state.signer, bearer(&headers)?)?;
    Ok(Json(json!({
        "id": claims.sub,
        "name": claims.name,
        "issued_at": claims.iat,
        "expires_at": claims.exp,
    })))
}
