//! Shared application state handed to every handler.

use crate::config::Config;
use crate::oauth::MsAuth;
use crate::session::now_unix;
use crate::sign::Signer;
use crate::store::Store;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// A device-code sign-in the user has started but not yet approved.
#[derive(Debug, Clone)]
pub struct DeviceFlow {
    /// Microsoft device code, kept server-side only.
    pub device_code: String,
    /// Short code the user types into the browser.
    pub user_code: String,
    /// Where the user should go.
    pub verification_uri: String,
    /// Ready-made instructions from Microsoft.
    pub message: Option<String>,
    /// Poll interval in seconds, as instructed by Microsoft.
    pub interval: i64,
    /// Unix time after which the flow is dead.
    pub expires_at: i64,
    /// Earliest unix time we may poll again (enforces `interval`).
    pub next_poll_at: i64,
}

impl DeviceFlow {
    pub fn new(
        device_code: String,
        user_code: String,
        verification_uri: String,
        message: Option<String>,
        interval: i64,
        expires_in: i64,
    ) -> Self {
        let now = now_unix();
        Self {
            device_code,
            user_code,
            verification_uri,
            message,
            interval: interval.max(1),
            expires_at: now + expires_in,
            next_poll_at: now,
        }
    }

    pub fn expired(&self) -> bool {
        now_unix() >= self.expires_at
    }
}

/// Cheaply clonable handle; every field is shared.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub store: Arc<Store>,
    pub signer: Arc<Signer>,
    /// `None` when `YHL_MS_CLIENT_ID` is not set — auth routes answer 503.
    pub ms: Option<Arc<MsAuth>>,
    /// Pending device-code flows keyed by our opaque handle.
    pub flows: Arc<Mutex<HashMap<String, DeviceFlow>>>,
}

impl AppState {
    pub fn new(config: Config, store: Arc<Store>, signer: Arc<Signer>) -> Self {
        let ms = config.ms_client_id.clone().map(MsAuth::new).map(Arc::new);
        Self {
            config: Arc::new(config),
            store,
            signer,
            ms,
            flows: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
