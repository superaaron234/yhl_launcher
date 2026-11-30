//! Microsoft account login: OAuth device-code flow, then the Xbox Live /
//! Minecraft service chain.
//!
//! This is the standard chain every third-party launcher uses:
//!
//! 1. `login.microsoftonline.com` — device code + token (scope `XboxLive.signin`)
//! 2. `user.auth.xboxlive.com`    — MSA token → Xbox Live token
//! 3. `xsts.auth.xboxlive.com`    — XBL token → XSTS token
//! 4. `api.minecraftservices.com` — XSTS token → Minecraft access token + profile
//!
//! All four hosts are listed as authorized endpoints in the repository README.

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;

const DEVICE_CODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const XBL_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_LOGIN_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
const SCOPE: &str = "XboxLive.signin offline_access";

/// What Microsoft told us about a freshly started device-code session.
#[derive(Debug, Clone, Deserialize)]
pub struct DeviceCodeGrant {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default = "default_interval")]
    pub interval: i64,
    #[serde(default = "default_expires")]
    pub expires_in: i64,
}

fn default_interval() -> i64 {
    5
}
fn default_expires() -> i64 {
    900
}

/// Result of one poll against the token endpoint.
pub enum PollOutcome {
    /// The user has not finished signing in yet — keep polling.
    Pending,
    /// We polled faster than Microsoft allows.
    SlowDown,
    /// The device code expired; the user must restart the flow.
    Expired,
    /// Sign-in completed and the Xbox/Minecraft chain succeeded.
    Complete(MinecraftProfile),
}

/// The Minecraft account behind a successful login.
#[derive(Debug, Clone, Deserialize)]
pub struct MinecraftProfile {
    /// Dashless 32-character profile id.
    pub id: String,
    pub name: String,
}

/// Thin client over the Microsoft / Xbox / Minecraft endpoints.
#[derive(Clone)]
pub struct MsAuth {
    client: reqwest::Client,
    client_id: String,
}

impl MsAuth {
    pub fn new(client_id: impl Into<String>) -> Self {
        let client = reqwest::Client::builder()
            .user_agent(concat!("yhl-server/", env!("CARGO_PKG_VERSION")))
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap_or_default();
        Self {
            client,
            client_id: client_id.into(),
        }
    }

    /// Ask Microsoft for a device code the user can type in a browser.
    pub async fn start_device_code(&self) -> Result<DeviceCodeGrant> {
        let response = self
            .client
            .post(DEVICE_CODE_URL)
            .form(&[("client_id", self.client_id.as_str()), ("scope", SCOPE)])
            .send()
            .await
            .context("device code request failed")?;

        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(anyhow!("microsoft device code rejected: {status} {text}"));
        }
        serde_json::from_str(&text).context("unexpected device code response")
    }

    /// Poll the token endpoint once and, if approved, finish the login chain.
    pub async fn poll(&self, device_code: &str) -> Result<PollOutcome> {
        let response = self
            .client
            .post(TOKEN_URL)
            .form(&[
                (
                    "grant_type",
                    "urn:ietf:params:oauth:grant-type:device_code",
                ),
                ("client_id", self.client_id.as_str()),
                ("device_code", device_code),
            ])
            .send()
            .await
            .context("token poll failed")?;

        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        let value: serde_json::Value = serde_json::from_str(&text)
            .with_context(|| format!("unexpected token response: {text}"))?;

        if status.is_success() {
            let access_token = value
                .get("access_token")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("token response has no access_token"))?;
            let profile = self.complete_login(access_token).await?;
            return Ok(PollOutcome::Complete(profile));
        }

        match value.get("error").and_then(|v| v.as_str()).unwrap_or("") {
            "authorization_pending" => Ok(PollOutcome::Pending),
            "slow_down" => Ok(PollOutcome::SlowDown),
            "expired_token" | "code_expired" => Ok(PollOutcome::Expired),
            other => Err(anyhow!(
                "microsoft sign-in failed ({other}): {}",
                value
                    .get("error_description")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
            )),
        }
    }

    /// MSA access token → Xbox Live → XSTS → Minecraft access token → profile.
    async fn complete_login(&self, msa_access_token: &str) -> Result<MinecraftProfile> {
        // 1. Xbox Live user token.
        let xbl_body = serde_json::json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={msa_access_token}")
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        });
        let xbl: XboxToken = self
            .client
            .post(XBL_URL)
            .json(&xbl_body)
            .send()
            .await
            .context("xbox live authentication failed")?
            .json()
            .await
            .context("unexpected xbox live response")?;

        // 2. XSTS token for Minecraft.
        let xsts_body = serde_json::json!({
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [xbl.token]
            },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        });
        let xsts: XboxToken = self
            .client
            .post(XSTS_URL)
            .json(&xsts_body)
            .send()
            .await
            .context("xsts authorization failed")?
            .json()
            .await
            .context("unexpected xsts response")?;

        let uhs = xsts
            .display_claims
            .xui
            .first()
            .map(|entry| entry.uhs.clone())
            .ok_or_else(|| anyhow!("xsts response has no user hash"))?;

        // 3. Minecraft access token.
        let mc_body = serde_json::json!({
            "identityToken": format!("XBL3.0 x={uhs};{}", xsts.token)
        });
        let mc: serde_json::Value = self
            .client
            .post(MC_LOGIN_URL)
            .json(&mc_body)
            .send()
            .await
            .context("minecraft login failed")?
            .json()
            .await
            .context("unexpected minecraft login response")?;
        let mc_token = mc
            .get("access_token")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("minecraft login returned no access_token"))?;

        // 4. Profile (also proves the account actually owns the game).
        let profile: MinecraftProfile = self
            .client
            .get(MC_PROFILE_URL)
            .bearer_auth(mc_token)
            .send()
            .await
            .context("minecraft profile request failed")?
            .json()
            .await
            .context("this account does not own Minecraft: Java Edition")?;

        Ok(profile)
    }
}

#[derive(Debug, Deserialize)]
struct XboxToken {
    #[serde(rename = "Token")]
    token: String,
    #[serde(rename = "DisplayClaims")]
    display_claims: DisplayClaims,
}

#[derive(Debug, Deserialize)]
struct DisplayClaims {
    xui: Vec<Xui>,
}

#[derive(Debug, Deserialize)]
struct Xui {
    uhs: String,
}
