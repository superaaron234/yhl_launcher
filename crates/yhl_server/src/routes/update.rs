//! `POST /api/v1/update` — does the client's copy of a pack need replacing?

use crate::error::{AppError, AppResult};
use crate::manifest::{UpdateRequest, UpdateResponse};
use crate::state::AppState;
use axum::extract::State;
use axum::Json;

pub async fn check(
    State(state): State<AppState>,
    Json(request): Json<UpdateRequest>,
) -> AppResult<Json<UpdateResponse>> {
    let pack = state
        .store
        .get(&request.pack_id)
        .ok_or_else(|| AppError::NotFound(format!("unknown pack `{}`", request.pack_id)))?;

    let latest = pack.manifest.pack_version;
    let available = request.installed_pack_version < latest;
    // A floor makes an update mandatory for copies that fell too far behind
    // (a protocol change, a removed mod, …). Set with YHL_MANDATORY_BELOW.
    let mandatory = available
        && state
            .config
            .mandatory_below
            .is_some_and(|floor| request.installed_pack_version < floor);

    Ok(Json(UpdateResponse {
        update_available: available,
        mandatory,
        pack: available.then(|| pack.signed.clone()),
    }))
}
