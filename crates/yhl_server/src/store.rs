//! In-memory index of the packs published under `<data_dir>/packs/`.

use crate::manifest::{PackManifest, SignedManifest};
use crate::sign;
use anyhow::{anyhow, Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

/// One published pack: its manifest plus where the artifact lives.
pub struct LoadedPack {
    pub signed: SignedManifest,
    pub manifest: PackManifest,
    pub artifact: PathBuf,
}

/// Directory-backed pack registry, refreshed by [`Store::reload`].
pub struct Store {
    packs_dir: PathBuf,
    packs: RwLock<HashMap<String, Arc<LoadedPack>>>,
}

impl Store {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            packs_dir: data_dir.join("packs"),
            packs: RwLock::new(HashMap::new()),
        }
    }

    /// Path of the sealed artifact for `id`.
    pub fn artifact_path(&self, id: &str) -> PathBuf {
        self.packs_dir.join(id).join(format!("{id}.yhlp"))
    }

    /// Directory holding build output for `id` (used by `build-pack`).
    pub fn pack_dir(&self, id: &str) -> PathBuf {
        self.packs_dir.join(id)
    }

    /// Re-scan the packs directory. Returns how many packs are published.
    pub fn reload(&self) -> Result<usize> {
        std::fs::create_dir_all(&self.packs_dir)
            .with_context(|| format!("creating {}", self.packs_dir.display()))?;

        let mut loaded: HashMap<String, Arc<LoadedPack>> = HashMap::new();
        for entry in std::fs::read_dir(&self.packs_dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let manifest_path = entry.path().join("manifest.json");
            if !manifest_path.exists() {
                continue;
            }
            match load_one(&manifest_path) {
                Ok(pack) => {
                    loaded.insert(pack.manifest.id.clone(), Arc::new(pack));
                }
                Err(e) => {
                    tracing::error!(
                        path = %manifest_path.display(),
                        error = %e,
                        "skipping unreadable pack manifest"
                    );
                }
            }
        }

        let count = loaded.len();
        *self.packs.write().unwrap() = loaded;
        Ok(count)
    }

    /// All packs, sorted by display name.
    pub fn list(&self) -> Vec<Arc<LoadedPack>> {
        let guard = self.packs.read().unwrap();
        let mut all: Vec<_> = guard.values().cloned().collect();
        all.sort_by(|a, b| a.manifest.name.cmp(&b.manifest.name));
        all
    }

    pub fn get(&self, id: &str) -> Option<Arc<LoadedPack>> {
        self.packs.read().unwrap().get(id).cloned()
    }
}

fn load_one(manifest_path: &Path) -> Result<LoadedPack> {
    let raw = std::fs::read(manifest_path)
        .with_context(|| format!("reading {}", manifest_path.display()))?;
    let signed: SignedManifest =
        serde_json::from_slice(&raw).context("manifest.json is not a SignedManifest")?;

    if signed.algorithm != "ed25519" {
        return Err(anyhow!("unsupported signature algorithm {}", signed.algorithm));
    }

    // Self-check: a manifest we serve must verify against the key it names,
    // otherwise we would be handing clients something they will reject anyway.
    sign::verify_b64(
        &signed.public_key,
        &signed.manifest.canonical_bytes(),
        &signed.signature,
    )
    .context("manifest signature is invalid")?;

    let artifact = manifest_path
        .parent()
        .ok_or_else(|| anyhow!("manifest has no parent directory"))?
        .join(format!("{}.yhlp", signed.manifest.id));
    if !artifact.exists() {
        return Err(anyhow!("artifact {} is missing", artifact.display()));
    }

    let manifest = signed.manifest.clone();
    Ok(LoadedPack {
        signed,
        manifest,
        artifact,
    })
}
