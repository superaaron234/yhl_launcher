//! `.yhlp` artifact container.
//!
//! A `.yhlp` file is an ordinary zip whose bytes have been scrambled, wrapped
//! in a small header. Stock unzip tools cannot open it (the payload is not a
//! valid zip any more), which is the "稍微改一点，让传统解压工具打不开"
//! requirement. It is deliberately *not* strong encryption: the launcher ships
//! the key, so this only raises the effort needed to peek inside a pack.
//!
//! Layout (little endian):
//!
//! ```text
//! offset  size  field
//! 0       4     magic  b"YHLP"
//! 4       2     format version (currently 1)
//! 6       2     flags (reserved, 0)
//! 8       4     reserved (0)
//! 12      12    nonce
//! 24      8     plaintext length
//! 32      32    SHA-256 of the plaintext zip
//! 64      ..    payload = plaintext XOR keystream(nonce)
//! ```

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};

pub const MAGIC: &[u8; 4] = b"YHLP";
pub const FORMAT_VERSION: u16 = 1;
pub const HEADER_LEN: usize = 64;
const NONCE_LEN: usize = 12;

/// Key material for the (weak, deliberate) obfuscation layer.
///
/// This constant is compiled into both the server and the launcher. Changing it
/// invalidates every artifact on disk, so treat it as part of the file format.
const PACK_KEY: [u8; 32] = [
    0x59, 0x48, 0x4c, 0x4d, 0x43, 0x2d, 0x70, 0x61, 0x63, 0x6b, 0x2d, 0x76, 0x31, 0x2d, 0x6b, 0x65,
    0x79, 0x2d, 0x63, 0x68, 0x61, 0x6e, 0x67, 0x65, 0x2d, 0x6d, 0x65, 0x2d, 0x6e, 0x6f, 0x77,
    0x21,
];

/// SHA-256-CTR keystream: block `i` is `SHA256(key || nonce || i)`.
///
/// 32-byte blocks are plenty for the throughput we need (pack building happens
/// once per release, not per request).
fn xor_keystream(nonce: &[u8; NONCE_LEN], buf: &mut [u8]) {
    let mut counter: u64 = 0;
    for chunk in buf.chunks_mut(32) {
        let mut hasher = Sha256::new();
        hasher.update(PACK_KEY);
        hasher.update(nonce);
        hasher.update(counter.to_le_bytes());
        let block = hasher.finalize();
        for (dst, key) in chunk.iter_mut().zip(block.iter()) {
            *dst ^= key;
        }
        counter += 1;
    }
}

/// Seal a plaintext zip into `.yhlp` bytes.
pub fn seal(plain: &[u8]) -> Result<Vec<u8>> {
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::getrandom(&mut nonce).map_err(|e| anyhow!("os random failed: {e}"))?;

    let digest = Sha256::digest(plain);
    let mut out = Vec::with_capacity(HEADER_LEN + plain.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // flags
    out.extend_from_slice(&0u32.to_le_bytes()); // reserved
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&(plain.len() as u64).to_le_bytes());
    out.extend_from_slice(&digest);

    let mut payload = plain.to_vec();
    xor_keystream(&nonce, &mut payload);
    out.extend_from_slice(&payload);
    Ok(out)
}

/// Reverse [`seal`], returning the plain zip bytes.
pub fn open(blob: &[u8]) -> Result<Vec<u8>> {
    if blob.len() < HEADER_LEN {
        return Err(anyhow!("file is too small to be a .yhlp artifact"));
    }
    if &blob[0..4] != MAGIC {
        return Err(anyhow!("bad magic: not a .yhlp artifact"));
    }
    let version = u16::from_le_bytes([blob[4], blob[5]]);
    if version != FORMAT_VERSION {
        return Err(anyhow!("unsupported .yhlp format version {version}"));
    }
    let mut nonce = [0u8; NONCE_LEN];
    nonce.copy_from_slice(&blob[12..24]);
    let plain_len = u64::from_le_bytes(blob[24..32].try_into().unwrap()) as usize;
    let expected_digest = &blob[32..64];

    let payload = &blob[HEADER_LEN..];
    if payload.len() != plain_len {
        return Err(anyhow!(
            "truncated artifact: header says {plain_len} bytes, payload has {}",
            payload.len()
        ));
    }

    let mut plain = payload.to_vec();
    xor_keystream(&nonce, &mut plain);

    let actual = Sha256::digest(&plain);
    if actual.as_slice() != expected_digest {
        return Err(anyhow!("artifact checksum mismatch"));
    }
    Ok(plain)
}

/// True when `bytes` starts with the `.yhlp` magic.
pub fn is_sealed(bytes: &[u8]) -> bool {
    bytes.len() >= 4 && &bytes[0..4] == MAGIC
}
