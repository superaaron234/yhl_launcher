//! Server configuration, entirely from environment variables.

use std::path::PathBuf;

/// Runtime configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// Bind address, e.g. `0.0.0.0:8080`.
    pub addr: String,
    /// Root of the data directory (`packs/` lives inside it).
    pub data_dir: PathBuf,
    /// Ed25519 private key file (32 raw bytes). Created when missing.
    pub signing_key: PathBuf,
    /// Bearer token required by `/api/v1/admin/*`. Admin routes are disabled when unset.
    pub admin_token: Option<String>,
    /// Azure application (client) id used for Microsoft device-code login.
    /// Auth routes answer 503 when unset.
    pub ms_client_id: Option<String>,
    /// Public base URL used when building absolute download links.
    pub public_base_url: Option<String>,
    /// Lifetime of issued session tokens, in seconds.
    pub session_ttl_secs: i64,
    /// Installed packs older than this are flagged `mandatory` by `/update`.
    pub mandatory_below: Option<u64>,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            addr: env_or("YHL_SERVER_ADDR", "127.0.0.1:8080"),
            data_dir: PathBuf::from(env_or("YHL_DATA_DIR", "data")),
            signing_key: PathBuf::from(env_or("YHL_SIGNING_KEY", "data/signing.key")),
            admin_token: env_opt("YHL_ADMIN_TOKEN"),
            ms_client_id: env_opt("YHL_MS_CLIENT_ID"),
            public_base_url: env_opt("YHL_PUBLIC_BASE_URL"),
            session_ttl_secs: env_or("YHL_SESSION_TTL_SECS", "86400")
                .parse()
                .unwrap_or(86_400),
            mandatory_below: env_opt("YHL_MANDATORY_BELOW").and_then(|v| v.parse().ok()),
        }
    }
}

fn env_or(key: &str, default: &str) -> String {
    match std::env::var(key) {
        Ok(v) if !v.trim().is_empty() => v,
        _ => default.to_string(),
    }
}

fn env_opt(key: &str) -> Option<String> {
    match std::env::var(key) {
        Ok(v) if !v.trim().is_empty() => Some(v),
        _ => None,
    }
}
