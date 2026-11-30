//! On-disk manifest format for a single distributable pack ("游戏" in the launcher UI).
//!
//! A manifest is stored next to the packed artifact:
//!
//! ```text
//! <data_dir>/packs/<id>/manifest.json   <- SignedManifest (this file)
//! <data_dir>/packs/<id>/<id>.yhlp       <- sealed artifact served to clients
//! ```
//!
//! `manifest.json` is signed with Ed25519 over the exact bytes produced by
//! `serde_json::to_vec(&PackManifest)`. `PackManifest` is a struct (not a map),
//! so field order — and therefore the signed byte string — is deterministic.

use serde::{Deserialize, Serialize};

/// Bumped when the *manifest schema* changes (not when a pack content changes).
pub const MANIFEST_SCHEMA: u32 = 1;

/// One file inside a pack, relative to the pack root, using `/` separators.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    /// Relative path inside the pack (always `/` separated).
    pub path: String,
    /// Lower-case hex SHA-256 of the file contents.
    pub sha256: String,
    /// Size in bytes.
    pub size: u64,
}

/// Everything a client needs to decide whether to install, and to verify it did.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackManifest {
    /// Manifest schema version.
    pub schema: u32,
    /// Stable pack identifier (`[a-z0-9._-]`), unique per pack.
    pub id: String,
    /// Display name shown in the launcher.
    pub name: String,
    /// One-line description.
    pub summary: String,
    /// Monotonic content revision. Any content change must bump this.
    pub pack_version: u64,
    /// Minecraft version this pack targets, e.g. `1.21.1`.
    pub mc_version: String,
    /// Mod loader: `vanilla`, `fabric`, `neoforge` or `forge`.
    pub loader: String,
    /// Loader version string (`""` for vanilla).
    pub loader_version: String,
    /// Recommended Java major version.
    pub java_major: u32,
    /// Unix timestamp (seconds) of the release.
    pub released_at: i64,
    /// Size of the sealed artifact served by `/download`.
    pub download_size: u64,
    /// Lower-case hex SHA-256 of the sealed artifact.
    pub download_sha256: String,
    /// Lower-case hex SHA-256 of the inner (plain) archive, before sealing.
    pub content_sha256: String,
    /// Per-file hashes; the client verifies these after installing so the user
    /// can neither tamper with nor silently break a pack (requirement B).
    pub files: Vec<FileEntry>,
}

impl PackManifest {
    /// Deterministic byte string that gets signed.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("PackManifest is always serialisable")
    }
}

/// A manifest plus the signature that authenticates it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedManifest {
    /// Algorithm identifier; clients must reject anything but `ed25519`.
    pub algorithm: String,
    /// Short id of the signing key, so clients can pick the pinned public key.
    pub key_id: String,
    /// Hex Ed25519 public key of the signer, for client-side pinning checks.
    pub public_key: String,
    /// Base64 (standard alphabet, padded) Ed25519 signature over the canonical bytes.
    pub signature: String,
    /// The signed payload.
    pub manifest: PackManifest,
}

/// Response body for `GET /api/v1/packs`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackList {
    pub packs: Vec<SignedManifest>,
}

/// Request body for `POST /api/v1/update`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRequest {
    /// Pack the client has installed.
    pub pack_id: String,
    /// `pack_version` currently installed, or `0` when the pack is not installed.
    pub installed_pack_version: u64,
    /// Launcher version, for server-side telemetry and future gating.
    #[serde(default)]
    pub launcher_version: String,
}

/// Response body for `POST /api/v1/update`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateResponse {
    /// True when the pack is missing locally or a newer `pack_version` exists.
    pub update_available: bool,
    /// True when the installed pack is too old to keep playing.
    pub mandatory: bool,
    /// The authoritative signed manifest, or `null` when up to date.
    pub pack: Option<SignedManifest>,
}
