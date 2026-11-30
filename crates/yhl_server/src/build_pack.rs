//! `build-pack`: turn a directory into a signed, sealed `.yhlp` artifact.

use crate::manifest::{FileEntry, PackManifest, SignedManifest, MANIFEST_SCHEMA};
use crate::pack;
use crate::session::now_unix;
use crate::sign::Signer;
use anyhow::{anyhow, Context, Result};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Everything `build-pack` needs, already parsed from the command line.
pub struct BuildOptions {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub mc_version: String,
    pub loader: String,
    pub loader_version: String,
    pub java_major: u32,
    /// Where the pack sources live.
    pub src: PathBuf,
    /// `<data_dir>/packs/<id>`, where the artifact and manifest are written.
    pub out: PathBuf,
    /// Explicit revision; `None` means "one more than what is already published".
    pub pack_version: Option<u64>,
}

/// One file collected from the source tree.
struct Collected {
    relative: String,
    path: PathBuf,
    size: u64,
    sha256: String,
}

pub fn run(options: BuildOptions, signer: &Signer) -> Result<()> {
    if !options.src.is_dir() {
        return Err(anyhow!("{} is not a directory", options.src.display()));
    }
    if !options
        .id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
    {
        return Err(anyhow!(
            "pack id `{}` may only contain a-z, 0-9, '-', '_' and '.'",
            options.id
        ));
    }

    let mut files = Vec::new();
    walk(&options.src, &options.src, &mut files)?;
    if files.is_empty() {
        return Err(anyhow!("{} contains no files", options.src.display()));
    }
    files.sort_by(|a, b| a.relative.cmp(&b.relative));

    // A normal zip first — that is what every other tool would have produced.
    let zip_bytes = zip_tree(&files)?;

    // …then seal it, so a stock unzip tool cannot open the artifact.
    let sealed = pack::seal(&zip_bytes)?;

    std::fs::create_dir_all(&options.out)
        .with_context(|| format!("creating {}", options.out.display()))?;
    let artifact = options.out.join(format!("{}.yhlp", options.id));
    std::fs::write(&artifact, &sealed)
        .with_context(|| format!("writing {}", artifact.display()))?;

    let pack_version = match options.pack_version {
        Some(version) => version,
        None => next_version(&options.out.join("manifest.json")),
    };

    let manifest = PackManifest {
        schema: MANIFEST_SCHEMA,
        id: options.id.clone(),
        name: options.name,
        summary: options.summary,
        pack_version,
        mc_version: options.mc_version,
        loader: options.loader,
        loader_version: options.loader_version,
        java_major: options.java_major,
        released_at: now_unix(),
        download_size: sealed.len() as u64,
        download_sha256: hex::encode(Sha256::digest(&sealed)),
        content_sha256: hex::encode(Sha256::digest(&zip_bytes)),
        files: files
            .iter()
            .map(|file| FileEntry {
                path: file.relative.clone(),
                sha256: file.sha256.clone(),
                size: file.size,
            })
            .collect(),
    };

    let signed = SignedManifest {
        algorithm: "ed25519".into(),
        key_id: signer.key_id.clone(),
        public_key: signer.public_hex(),
        signature: signer.sign_b64(&manifest.canonical_bytes()),
        manifest,
    };

    let manifest_path = options.out.join("manifest.json");
    let json = serde_json::to_vec_pretty(&signed)?;
    std::fs::write(&manifest_path, json)
        .with_context(|| format!("writing {}", manifest_path.display()))?;

    println!(
        "pack {} v{} ({} files, {} bytes sealed)\n  artifact: {}\n  manifest: {}",
        signed.manifest.id,
        pack_version,
        signed.manifest.files.len(),
        signed.manifest.download_size,
        artifact.display(),
        manifest_path.display()
    );
    Ok(())
}

/// `decode`: write the plain zip back out, so an operator can inspect a pack.
pub fn decode(artifact: &Path, out: &Path) -> Result<()> {
    let sealed = std::fs::read(artifact)
        .with_context(|| format!("reading {}", artifact.display()))?;
    let zip = pack::open(&sealed)?;
    std::fs::write(out, &zip).with_context(|| format!("writing {}", out.display()))?;
    println!("{} -> {} ({} bytes)", artifact.display(), out.display(), zip.len());
    Ok(())
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<Collected>) -> Result<()> {
    for entry in std::fs::read_dir(dir).with_context(|| format!("listing {}", dir.display()))? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        // Symlinks are skipped: following them could escape the source tree.
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            walk(root, &path, out)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let relative = path
            .strip_prefix(root)?
            .to_string_lossy()
            .replace('\\', "/");
        let data = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let sha256 = hex::encode(Sha256::digest(&data));
        out.push(Collected {
            relative,
            path,
            size: data.len() as u64,
            sha256,
        });
    }
    Ok(())
}

fn zip_tree(files: &[Collected]) -> Result<Vec<u8>> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut buffer);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o644);
        for file in files {
            let data = std::fs::read(&file.path)
                .with_context(|| format!("re-reading {}", file.path.display()))?;
            writer.start_file(file.relative.as_str(), options)?;
            writer.write_all(&data)?;
        }
        writer.finish()?;
    }
    Ok(buffer.into_inner())
}

/// `pack_version` of the manifest already published here, plus one.
fn next_version(manifest_path: &Path) -> u64 {
    std::fs::read(manifest_path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<SignedManifest>(&bytes).ok())
        .map(|signed| signed.manifest.pack_version + 1)
        .unwrap_or(1)
}
