//! Pack listing, pack detail, and the artifact download (with HTTP Range).

use crate::error::{AppError, AppResult};
use crate::manifest::{PackList, SignedManifest};
use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Response;
use axum::Json;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

/// Every published pack, each with its signature.
pub async fn list(State(state): State<AppState>) -> AppResult<Json<PackList>> {
    let packs = state
        .store
        .list()
        .into_iter()
        .map(|pack| pack.signed.clone())
        .collect();
    Ok(Json(PackList { packs }))
}

/// One pack by id.
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<SignedManifest>> {
    let pack = state
        .store
        .get(&id)
        .ok_or_else(|| AppError::NotFound(format!("unknown pack `{id}`")))?;
    Ok(Json(pack.signed.clone()))
}

/// Download the sealed `.yhlp` artifact. Supports `Range` so a dropped
/// connection resumes instead of restarting a multi-hundred-MB download.
pub async fn download(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let pack = state
        .store
        .get(&id)
        .ok_or_else(|| AppError::NotFound(format!("unknown pack `{id}`")))?;

    let file = tokio::fs::File::open(&pack.artifact).await?;
    let total = file.metadata().await?.len();
    if total == 0 {
        return Err(AppError::Internal(format!("artifact for `{id}` is empty")));
    }

    let requested = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| parse_range(value, total));

    let (status, start, end) = match requested {
        Some((start, end)) => (StatusCode::PARTIAL_CONTENT, start, end),
        None => (StatusCode::OK, 0, total - 1),
    };
    let length = end - start + 1;

    let mut file = file;
    if start > 0 {
        file.seek(std::io::SeekFrom::Start(start)).await?;
    }
    let stream = ReaderStream::new(file.take(length));

    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, length.to_string())
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{id}.yhlp\""),
        );
    if status == StatusCode::PARTIAL_CONTENT {
        builder = builder.header(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{total}"),
        );
    }

    builder
        .body(Body::from_stream(stream))
        .map_err(|error| AppError::Internal(error.to_string()))
}

/// Parse a single-range `Range: bytes=…` header into an inclusive pair.
///
/// Forms handled: `bytes=a-b`, `bytes=a-`, `bytes=-n`. Anything malformed (or
/// a multi-range request) is ignored, so the caller serves the whole file.
fn parse_range(value: &str, total: u64) -> Option<(u64, u64)> {
    let spec = value.trim().strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (start, end) = spec.split_once('-')?;

    if start.trim().is_empty() {
        // Suffix range: the last `n` bytes.
        let suffix: u64 = end.trim().parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total.saturating_sub(suffix);
        return Some((start, total - 1));
    }

    let start: u64 = start.trim().parse().ok()?;
    if start >= total {
        return None;
    }
    let end = match end.trim() {
        "" => total - 1,
        value => value.parse::<u64>().ok()?.min(total - 1),
    };
    (end >= start).then_some((start, end))
}

#[cfg(test)]
mod tests {
    use super::parse_range;

    #[test]
    fn whole_and_partial_ranges() {
        assert_eq!(parse_range("bytes=0-9", 100), Some((0, 9)));
        assert_eq!(parse_range("bytes=90-", 100), Some((90, 99)));
        assert_eq!(parse_range("bytes=-10", 100), Some((90, 99)));
        assert_eq!(parse_range("bytes=95-999", 100), Some((95, 99)));
    }

    #[test]
    fn rejects_what_it_cannot_serve() {
        assert_eq!(parse_range("items=0-1", 100), None);
        assert_eq!(parse_range("bytes=0-1,5-6", 100), None);
        assert_eq!(parse_range("bytes=100-", 100), None);
        assert_eq!(parse_range("bytes=-0", 100), None);
    }
}
