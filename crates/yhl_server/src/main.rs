//! `yhl-server` — the YHLMC launcher backend.
//!
//! ```text
//! yhl-server serve                     # run the HTTP API (see `Config` for env vars)
//! yhl-server gen-key [--out PATH]      # create an Ed25519 key pair (32 raw bytes)
//! yhl-server public-key [--key PATH]   # print the public key of an existing key
//! yhl-server build-pack …              # zip + seal + sign one pack
//! yhl-server decode ARTIFACT --out ZIP # unseal an artifact for inspection
//! ```

mod build_pack;
mod config;
mod error;
mod manifest;
mod oauth;
mod pack;
mod routes;
mod session;
mod sign;
mod state;
mod store;

use anyhow::{anyhow, Context, Result};
use config::Config;
use sign::Signer;
use state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use store::Store;

fn main() {
    if let Err(error) = run() {
        eprintln!("yhl-server: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "serve".to_string());
    let rest: Vec<String> = args.collect();

    match command.as_str() {
        "serve" => serve(),
        "gen-key" => gen_key(&rest, false),
        "public-key" => gen_key(&rest, true),
        "build-pack" => build(&rest),
        "decode" => decode(&rest),
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "--version" | "-V" => {
            println!("yhl-server {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        other => Err(anyhow!("unknown command `{other}`; run `yhl-server help`")),
    }
}

fn print_help() {
    println!(
        "yhl-server {}\n\
         \n\
         Commands:\n  \
         serve                          run the HTTP API\n  \
         gen-key [--out PATH]           create an Ed25519 signing key\n  \
         public-key [--key PATH]        print an existing key's public half\n  \
         build-pack --id ID --name N --src DIR [options]\n  \
         decode ARTIFACT --out ZIP      unseal a .yhlp artifact\n\
         \n\
         Environment:\n  \
         YHL_SERVER_ADDR       bind address (default 127.0.0.1:8080)\n  \
         YHL_DATA_DIR          data root (default ./data)\n  \
         YHL_SIGNING_KEY       key file (default ./data/signing.key)\n  \
         YHL_ADMIN_TOKEN       enables POST /api/v1/admin/reload\n  \
         YHL_MS_CLIENT_ID      Azure application id for Microsoft sign-in\n  \
         YHL_PUBLIC_BASE_URL   absolute URL printed in docs/links\n  \
         YHL_SESSION_TTL_SECS  session token lifetime (default 86400)\n  \
         YHL_MANDATORY_BELOW   installed pack_version below which updates are mandatory",
        env!("CARGO_PKG_VERSION")
    );
}

// ── serve ───────────────────────────────────────────────────────────────────

fn serve() -> Result<()> {
    use tracing_subscriber::EnvFilter;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    let config = Config::from_env();
    let store = Arc::new(Store::new(&config.data_dir));
    let packs = store.reload().context("scanning the packs directory")?;
    let signer = Arc::new(Signer::load_or_create(&config.signing_key)?);

    tracing::info!(
        addr = %config.addr,
        data_dir = %config.data_dir.display(),
        packs,
        key_id = %signer.key_id,
        auth = config.ms_client_id.is_some(),
        "yhl-server starting"
    );

    let state = AppState::new(config.clone(), store, signer);
    let app = routes::router(state);

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("building the tokio runtime")?;

    runtime.block_on(async move {
        let listener = tokio::net::TcpListener::bind(&config.addr)
            .await
            .with_context(|| format!("binding {}", config.addr))?;
        tracing::info!(addr = %config.addr, "listening");
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await
            .context("serving")?;
        Ok::<(), anyhow::Error>(())
    })?;

    Ok(())
}

// ── keys ────────────────────────────────────────────────────────────────────

fn gen_key(args: &[String], print_only: bool) -> Result<()> {
    let config = Config::from_env();
    let path = flag(args, "--key")
        .or_else(|| flag(args, "--out"))
        .map(PathBuf::from)
        .unwrap_or(config.signing_key);

    if print_only {
        let signer = Signer::load(&path)?;
        println!("key_id:     {}", signer.key_id);
        println!("public_key: {}", signer.public_hex());
        return Ok(());
    }

    if path.exists() {
        return Err(anyhow!(
            "{} already exists; delete it first if you really mean to rotate the key",
            path.display()
        ));
    }
    let signer = Signer::generate()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, signer.secret_bytes())
        .with_context(|| format!("writing {}", path.display()))?;
    println!("private key: {}", path.display());
    println!("key_id:      {}", signer.key_id);
    println!("public_key:  {}", signer.public_hex());
    println!("\nPin `public_key` in the launcher; manifests are signed with this key.");
    Ok(())
}

// ── build-pack / decode ─────────────────────────────────────────────────────

fn build(args: &[String]) -> Result<()> {
    let config = Config::from_env();
    let id = flag(args, "--id").ok_or_else(|| anyhow!("--id is required"))?;
    let name = flag(args, "--name").unwrap_or_else(|| id.clone());
    let src = flag(args, "--src")
        .map(PathBuf::from)
        .ok_or_else(|| anyhow!("--src is required"))?;
    let out = flag(args, "--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| config.data_dir.join("packs").join(&id));

    let options = build_pack::BuildOptions {
        id,
        name,
        summary: flag(args, "--summary").unwrap_or_default(),
        mc_version: flag(args, "--mc").unwrap_or_else(|| "1.21.1".into()),
        loader: flag(args, "--loader").unwrap_or_else(|| "fabric".into()),
        loader_version: flag(args, "--loader-version").unwrap_or_default(),
        java_major: flag(args, "--java")
            .and_then(|value| value.parse().ok())
            .unwrap_or(21),
        src,
        out,
        pack_version: flag(args, "--pack-version").and_then(|value| value.parse().ok()),
    };

    let signer = Signer::load_or_create(&config.signing_key)?;
    build_pack::run(options, &signer)
}

fn decode(args: &[String]) -> Result<()> {
    let artifact = args
        .first()
        .filter(|value| !value.starts_with("--"))
        .map(PathBuf::from)
        .ok_or_else(|| anyhow!("usage: yhl-server decode ARTIFACT.yhlp --out FILE.zip"))?;
    let out = flag(args, "--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| artifact.with_extension("zip"));
    build_pack::decode(&artifact, &out)
}

/// `--name value` lookup.
fn flag(args: &[String], name: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == name {
            return iter.next().cloned();
        }
        if let Some(value) = arg.strip_prefix(name).and_then(|rest| rest.strip_prefix('=')) {
            return Some(value.to_string());
        }
    }
    None
}
