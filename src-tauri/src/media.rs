use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use tokio::io::AsyncReadExt;
use uuid::Uuid;

pub const MAX_IMAGE_BYTES: u64 = 15 * 1024 * 1024; // 15 MiB
pub const MAX_VIDEO_BYTES: u64 = 150 * 1024 * 1024; // 150 MiB

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaKind {
    pub ext: &'static str,
    pub media_type: &'static str,
    pub mime_type: &'static str,
    pub max_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaAsset {
    pub filename: String,
    pub media_type: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub url_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaPathError {
    InvalidFilename,
    UnsupportedType,
    EscapesRoot,
    NotFound,
}

/// Validates an allowed local media extension (`png`, `jpg`, `jpeg`, `webp`, `mp4`, `webm`).
/// Explicitly rejects dangerous web formats such as `.svg`, `.html`, `.js`.
pub fn classify_extension(ext: &str) -> Option<MediaKind> {
    match ext.to_ascii_lowercase().as_str() {
        "png" => Some(MediaKind {
            ext: "png",
            media_type: "image",
            mime_type: "image/png",
            max_bytes: MAX_IMAGE_BYTES,
        }),
        "jpg" | "jpeg" => Some(MediaKind {
            ext: "jpg",
            media_type: "image",
            mime_type: "image/jpeg",
            max_bytes: MAX_IMAGE_BYTES,
        }),
        "webp" => Some(MediaKind {
            ext: "webp",
            media_type: "image",
            mime_type: "image/webp",
            max_bytes: MAX_IMAGE_BYTES,
        }),
        "mp4" => Some(MediaKind {
            ext: "mp4",
            media_type: "video",
            mime_type: "video/mp4",
            max_bytes: MAX_VIDEO_BYTES,
        }),
        "webm" => Some(MediaKind {
            ext: "webm",
            media_type: "video",
            mime_type: "video/webm",
            max_bytes: MAX_VIDEO_BYTES,
        }),
        _ => None,
    }
}

/// Validates that a stored media filename contains no traversal sequences, path separators,
/// null bytes, hidden dotfiles, or disallowed extensions.
pub fn validate_media_filename(filename: &str) -> Result<MediaKind, MediaPathError> {
    if filename.is_empty()
        || filename.len() > 255
        || filename.starts_with('.')
        || filename.contains('\0')
        || filename.contains("..")
        || filename.contains('/')
        || filename.contains('\\')
        || filename.chars().any(|c| c.is_control())
    {
        return Err(MediaPathError::InvalidFilename);
    }

    let path = Path::new(filename);
    let mut components = path.components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return Err(MediaPathError::InvalidFilename),
    }

    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .ok_or(MediaPathError::UnsupportedType)?;

    classify_extension(ext).ok_or(MediaPathError::UnsupportedType)
}

/// Validates file header magic bytes match the declared extension.
pub fn validate_magic_bytes(ext: &str, header: &[u8]) -> bool {
    match ext.to_ascii_lowercase().as_str() {
        "png" => {
            header.len() >= 8 && header[0..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]
        }
        "jpg" | "jpeg" => header.len() >= 3 && header[0..3] == [0xFF, 0xD8, 0xFF],
        "webp" => header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP",
        "mp4" => header.len() >= 12 && &header[4..8] == b"ftyp",
        "webm" => header.len() >= 4 && header[0..4] == [0x1A, 0x45, 0xDF, 0xA3],
        _ => false,
    }
}

/// Resolves and canonicalizes a media file strictly contained inside `media_dir`.
/// Blocks `..`, path separators, null bytes, disallowed extensions, and symlinks
/// pointing outside `media_dir`.
pub async fn resolve_safe_media_path(
    media_dir: &Path,
    filename: &str,
) -> Result<(PathBuf, MediaKind), MediaPathError> {
    let kind = validate_media_filename(filename)?;

    let canonical_dir = tokio::fs::canonicalize(media_dir)
        .await
        .map_err(|_| MediaPathError::NotFound)?;
    let candidate = canonical_dir.join(filename);
    let canonical_target = tokio::fs::canonicalize(&candidate)
        .await
        .map_err(|_| MediaPathError::NotFound)?;

    if !canonical_target.starts_with(&canonical_dir) {
        return Err(MediaPathError::EscapesRoot);
    }

    let metadata = tokio::fs::metadata(&canonical_target)
        .await
        .map_err(|_| MediaPathError::NotFound)?;
    if !metadata.is_file() {
        return Err(MediaPathError::NotFound);
    }

    Ok((canonical_target, kind))
}

fn sanitize_slug(stem: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
        if slug.len() >= 48 {
            break;
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "asset".to_string()
    } else {
        trimmed
    }
}

/// Validates and copies a local image or video asset into `media_dir` with a
/// sanitized `<uuid>_<slug>.<ext>` filename.
pub async fn import_media_asset(media_dir: &Path, source_path: &Path) -> AppResult<MediaAsset> {
    let metadata = tokio::fs::metadata(source_path).await.map_err(|_| {
        AppError::NotFound(format!("Source file not found: {}", source_path.display()))
    })?;

    if !metadata.is_file() {
        return Err(AppError::Media(
            "Selected path is not a regular file".into(),
        ));
    }

    let raw_ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .ok_or_else(|| AppError::Media("Media file must have a valid extension".into()))?;
    let kind = classify_extension(raw_ext).ok_or_else(|| {
        AppError::Media(format!(
            "Unsupported media extension '.{}'. Allowed: png, jpg, jpeg, webp, mp4, webm",
            raw_ext
        ))
    })?;

    let size_bytes = metadata.len();
    if size_bytes == 0 {
        return Err(AppError::Media("Media file is empty".into()));
    }
    if size_bytes > kind.max_bytes {
        return Err(AppError::Media(format!(
            "File size ({} bytes) exceeds maximum allowed limit ({} bytes) for {}",
            size_bytes, kind.max_bytes, kind.media_type
        )));
    }

    let mut file = tokio::fs::File::open(source_path).await?;
    let mut header = [0u8; 32];
    let read_len = file.read(&mut header).await?;
    if !validate_magic_bytes(raw_ext, &header[..read_len]) {
        return Err(AppError::Media(format!(
            "File header magic bytes do not match declared '.{}' format",
            raw_ext
        )));
    }

    tokio::fs::create_dir_all(media_dir).await?;

    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("asset");
    let slug = sanitize_slug(stem);
    let ext_lower = raw_ext.to_ascii_lowercase();
    let filename = format!("{}_{}.{}", Uuid::new_v4().simple(), slug, ext_lower);
    let dest_path = media_dir.join(&filename);

    tokio::fs::copy(source_path, &dest_path).await?;

    Ok(MediaAsset {
        url_path: format!("/media/{}", filename),
        filename,
        media_type: kind.media_type.to_string(),
        mime_type: kind.mime_type.to_string(),
        size_bytes,
    })
}

/// Lists all valid local media assets inside `media_dir` (ignoring escaping symlinks
/// or unsupported files).
pub async fn list_media_assets(media_dir: &Path) -> AppResult<Vec<MediaAsset>> {
    if !tokio::fs::try_exists(media_dir).await.unwrap_or(false) {
        return Ok(Vec::new());
    }

    let canonical_dir = tokio::fs::canonicalize(media_dir).await?;
    let mut entries = tokio::fs::read_dir(&canonical_dir).await?;
    let mut assets = Vec::new();

    while let Some(entry) = entries.next_entry().await? {
        let Ok(filename) = entry.file_name().into_string() else {
            continue;
        };
        let Ok(kind) = validate_media_filename(&filename) else {
            continue;
        };
        let Ok(canonical_target) = tokio::fs::canonicalize(entry.path()).await else {
            continue;
        };
        if !canonical_target.starts_with(&canonical_dir) {
            continue;
        }
        let Ok(meta) = tokio::fs::metadata(&canonical_target).await else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }

        assets.push(MediaAsset {
            url_path: format!("/media/{}", filename),
            filename,
            media_type: kind.media_type.to_string(),
            mime_type: kind.mime_type.to_string(),
            size_bytes: meta.len(),
        });
    }

    assets.sort_by(|a, b| a.filename.cmp(&b.filename));
    Ok(assets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal_and_dangerous_extensions() {
        assert_eq!(
            validate_media_filename("../secret.png"),
            Err(MediaPathError::InvalidFilename)
        );
        assert_eq!(
            validate_media_filename("sub/file.png"),
            Err(MediaPathError::InvalidFilename)
        );
        assert_eq!(
            validate_media_filename("sub\\file.png"),
            Err(MediaPathError::InvalidFilename)
        );
        assert_eq!(
            validate_media_filename("bad\0.png"),
            Err(MediaPathError::InvalidFilename)
        );
        assert_eq!(
            validate_media_filename(".hidden.png"),
            Err(MediaPathError::InvalidFilename)
        );
        assert_eq!(
            validate_media_filename("xss.svg"),
            Err(MediaPathError::UnsupportedType)
        );
        assert_eq!(
            validate_media_filename("page.html"),
            Err(MediaPathError::UnsupportedType)
        );
        assert!(validate_media_filename("abc_bg.png").is_ok());
        assert!(validate_media_filename("loop.mp4").is_ok());
        assert!(validate_media_filename("loop.webm").is_ok());
    }

    #[test]
    fn validates_magic_bytes_for_all_allowed_types() {
        assert!(validate_magic_bytes(
            "png",
            &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00]
        ));
        assert!(!validate_magic_bytes("png", b"<svg></svg>"));
        assert!(validate_magic_bytes("jpg", &[0xFF, 0xD8, 0xFF, 0xE0]));
        assert!(validate_magic_bytes(
            "webp",
            b"RIFF\x24\x00\x00\x00WEBPVP8 "
        ));
        assert!(validate_magic_bytes("mp4", b"\x00\x00\x00\x18ftypmp42"));
        assert!(validate_magic_bytes(
            "webm",
            &[0x1A, 0x45, 0xDF, 0xA3, 0x9F]
        ));
    }
}
