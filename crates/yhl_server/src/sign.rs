//! Ed25519 signing for manifests and session tokens.

use anyhow::{anyhow, Context, Result};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
// `Signer` is the dalek trait that provides `sign`; imported anonymously so it
// does not clash with this module's own `Signer` type.
use ed25519_dalek::{Signature, Signer as _, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};
use std::path::Path;

/// Holds the private key used to sign manifests and session tokens.
pub struct Signer {
    key: SigningKey,
    /// Short, stable identifier derived from the public key.
    pub key_id: String,
}

impl Signer {
    /// Load a 32-byte raw secret key, or create one when the file is missing.
    pub fn load_or_create(path: &Path) -> Result<Self> {
        if path.exists() {
            Self::load(path)
        } else {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
            }
            let signer = Self::generate()?;
            std::fs::write(path, signer.key.to_bytes())
                .with_context(|| format!("writing {}", path.display()))?;
            tracing::warn!(
                path = %path.display(),
                public_key = %signer.public_hex(),
                "no signing key found, generated a new one — pin this public key in the launcher"
            );
            Ok(signer)
        }
    }

    /// Load an existing 32-byte raw secret key.
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        let bytes: [u8; 32] = raw
            .as_slice()
            .try_into()
            .map_err(|_| anyhow!("{} must contain exactly 32 raw bytes", path.display()))?;
        Ok(Self::from_secret(bytes))
    }

    /// Generate a fresh key from the OS CSPRNG.
    pub fn generate() -> Result<Self> {
        let mut bytes = [0u8; 32];
        getrandom::getrandom(&mut bytes).map_err(|e| anyhow!("os random failed: {e}"))?;
        Ok(Self::from_secret(bytes))
    }

    fn from_secret(bytes: [u8; 32]) -> Self {
        let key = SigningKey::from_bytes(&bytes);
        let public = key.verifying_key().to_bytes();
        let digest = Sha256::digest(public);
        let key_id = hex::encode(&digest[..4]);
        Self { key_id, key }
    }

    /// Hex-encoded Ed25519 public key.
    pub fn public_hex(&self) -> String {
        hex::encode(self.key.verifying_key().to_bytes())
    }

    /// Raw 32-byte secret key, for writing a freshly generated key to disk.
    pub fn secret_bytes(&self) -> [u8; 32] {
        self.key.to_bytes()
    }

    /// Raw 64-byte Ed25519 signature over `message`.
    pub fn sign_raw(&self, message: &[u8]) -> [u8; 64] {
        self.key.sign(message).to_bytes()
    }

    /// Base64 signature over `message`.
    pub fn sign_b64(&self, message: &[u8]) -> String {
        STANDARD.encode(self.sign_raw(message))
    }
}

/// Verify a base64 Ed25519 signature produced by [`Signer::sign_b64`].
pub fn verify_b64(public_key_hex: &str, message: &[u8], signature_b64: &str) -> Result<()> {
    let sig_raw = STANDARD.decode(signature_b64).context("signature is not base64")?;
    verify_raw(public_key_hex, message, &sig_raw)
}

/// Verify a raw Ed25519 signature.
pub fn verify_raw(public_key_hex: &str, message: &[u8], signature: &[u8]) -> Result<()> {
    let pk: [u8; 32] = hex::decode(public_key_hex)
        .context("public key is not hex")?
        .as_slice()
        .try_into()
        .map_err(|_| anyhow!("public key must be 32 bytes"))?;
    let verifying = VerifyingKey::from_bytes(&pk).context("invalid public key")?;
    let sig_bytes: [u8; 64] = signature
        .try_into()
        .map_err(|_| anyhow!("signature must be 64 bytes"))?;
    let signature = Signature::from_bytes(&sig_bytes);
    verifying
        .verify_strict(message, &signature)
        .context("signature does not match")
}
