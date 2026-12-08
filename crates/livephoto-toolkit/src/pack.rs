use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use livephoto_format::{
    AndroidBridgeV1, AppleBridgeV1, LivePhotoAsset, ManifestV1, OptionalChunk, WriterOptions,
};

#[derive(Debug, Clone)]
pub struct PackRequest {
    pub manifest: PathBuf,
    pub photo: PathBuf,
    pub video: PathBuf,
    pub out: PathBuf,
    pub thumbnail: Option<PathBuf>,
    pub exif_raw: Option<PathBuf>,
    pub xmp: Option<PathBuf>,
    pub apple_bridge_json: Option<PathBuf>,
    pub android_bridge_json: Option<PathBuf>,
    pub emit_crc32c: bool,
}

#[derive(Debug, Clone)]
pub struct PackResult {
    pub output_path: PathBuf,
}

pub fn pack_livephoto(request: PackRequest) -> Result<PackResult> {
    let PackRequest {
        manifest,
        photo,
        video,
        out,
        thumbnail,
        exif_raw,
        xmp,
        apple_bridge_json,
        android_bridge_json,
        emit_crc32c,
    } = request;

    let manifest: ManifestV1 = serde_json::from_slice(
        &fs::read(&manifest).with_context(|| format!("read {}", manifest.display()))?,
    )
    .with_context(|| format!("parse {}", manifest.display()))?;
    let photo_bytes = fs::read(&photo).with_context(|| format!("read {}", photo.display()))?;
    let video_bytes = fs::read(&video).with_context(|| format!("read {}", video.display()))?;
    let optional_chunks = load_optional_chunks(
        thumbnail,
        exif_raw,
        xmp,
        apple_bridge_json,
        android_bridge_json,
    )?;

    let asset = LivePhotoAsset {
        manifest,
        photo: photo_bytes,
        video: video_bytes,
        optional_chunks,
    };
    asset.write_to_path(
        &out,
        WriterOptions {
            emit_crc32c,
            strict_validation: true,
        },
    )?;

    Ok(PackResult { output_path: out })
}

fn load_optional_chunks(
    thumbnail: Option<PathBuf>,
    exif_raw: Option<PathBuf>,
    xmp: Option<PathBuf>,
    apple_bridge_json: Option<PathBuf>,
    android_bridge_json: Option<PathBuf>,
) -> Result<Vec<OptionalChunk>> {
    let mut optional_chunks = Vec::new();

    if let Some(path) = thumbnail {
        optional_chunks.push(OptionalChunk::Thumbnail {
            mime: "application/octet-stream".to_string(),
            bytes: fs::read(&path).with_context(|| format!("read {}", path.display()))?,
        });
    }
    if let Some(path) = exif_raw {
        optional_chunks.push(OptionalChunk::ExifRaw(
            fs::read(&path).with_context(|| format!("read {}", path.display()))?,
        ));
    }
    if let Some(path) = xmp {
        optional_chunks.push(OptionalChunk::Xmp(
            fs::read(&path).with_context(|| format!("read {}", path.display()))?,
        ));
    }
    if let Some(path) = apple_bridge_json {
        let value: AppleBridgeV1 = serde_json::from_slice(
            &fs::read(&path).with_context(|| format!("read {}", path.display()))?,
        )?;
        optional_chunks.push(OptionalChunk::AppleBridge(value));
    }
    if let Some(path) = android_bridge_json {
        let value: AndroidBridgeV1 = serde_json::from_slice(
            &fs::read(&path).with_context(|| format!("read {}", path.display()))?,
        )?;
        optional_chunks.push(OptionalChunk::AndroidBridge(value));
    }

    Ok(optional_chunks)
}
