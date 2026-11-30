//! Compact Ed25519-signed session tokens.
//!
//! Format: `base64url(payload_json) "." base64url(signature)`. The payload is
//! signed with the same key that signs manifests, so the launcher only needs to
//! pin one public key.

use crate::error::{AppError, AppResult};
use crate::sign::{verify_raw, Signer};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::{Deserialize, Serialize};

/// Claims carried by a session token.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Minecraft profile id (dashless uuid).
    pub sub: String,
    /// Minecraft profile name.
    pub name: String,
    /// Issued at, unix seconds.
    pub iat: i64,
    /// Expiry, unix seconds.
    pub exp: i64,
    /// Signing key id, so clients can detect a rotated key.
    pub kid: String,
}

/// Issue a token for `sub` / `name`, valid for `ttl_secs`.
pub fn issue(signer: &Signer, sub: &str, name: &str, ttl_secs: i64) -> String {
    let now = now_unix();
    let claims = Claims {
        sub: sub.to_string(),
        name: name.to_string(),
        iat: now,
        exp: now + ttl_secs,
        kid: signer.key_id.clone(),
    };
    let payload = serde_json::to_vec(&claims).expect("Claims is serialisable");
    let signature = signer.sign_raw(&payload);
    format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(&payload),
        URL_SAFE_NO_PAD.encode(signature)
    )
}

/// Verify a token and return its claims.
pub fn verify(signer: &Signer, token: &str) -> AppResult<Claims> {
    let (payload_b64, sig_b64) = token
        .split_once('.')
        .ok_or_else(|| AppError::Unauthorized("malformed session token".into()))?;
    let payload = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| AppError::Unauthorized("malformed session token".into()))?;
    let signature = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| AppError::Unauthorized("malformed session token".into()))?;

    verify_raw(&signer.public_hex(), &payload, &signature)
        .map_err(|_| AppError::Unauthorized("invalid session signature".into()))?;

    let claims: Claims = serde_json::from_slice(&payload)
        .map_err(|_| AppError::Unauthorized("malformed session payload".into()))?;

    if claims.exp < now_unix() {
        return Err(AppError::Unauthorized("session expired".into()));
    }
    if claims.kid != signer.key_id {
        return Err(AppError::Unauthorized("session signed by another key".into()));
    }
    Ok(claims)
}

/// Current unix time in seconds.
pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
