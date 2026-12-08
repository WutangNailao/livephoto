use std::borrow::Cow;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use livephoto_format::{LivePhotoFile, PhotoFormat, VideoFormat};

use crate::inspect::{InspectRequest, inspect_livephoto};
use crate::media::{PhotoConvertRequest, VideoConvertRequest, convert_photo, convert_video};

#[derive(Debug)]
pub struct ExportedMedia<'a, F> {
    pub format: F,
    pub bytes: Cow<'a, [u8]>,
}

#[derive(Debug, Clone)]
pub struct ExportRequest {
    pub file: PathBuf,
    /// Directory to create for the two exported files. It must not already exist.
    pub out_dir: PathBuf,
    pub photo_format: Option<PhotoFormat>,
    pub video_format: Option<VideoFormat>,
}

#[derive(Debug, Clone)]
pub struct ExportResult {
    pub photo_path: PathBuf,
    pub video_path: PathBuf,
}

/// Export both primary media payloads, preserving any format that is not specified.
pub fn export_livephoto(request: ExportRequest) -> Result<ExportResult> {
    let asset = inspect_livephoto(InspectRequest {
        file: request.file,
        recovery: false,
        verify_checksums: true,
    })?
    .parsed;
    let photo = export_photo(&asset, request.photo_format)?;
    let video = export_video(&asset, request.video_format)?;
    let photo_path = request
        .out_dir
        .join(format!("photo.{}", photo.format.canonical_extension()));
    let video_path = request
        .out_dir
        .join(format!("video.{}", video.format.canonical_extension()));

    fs::create_dir(&request.out_dir)
        .with_context(|| format!("create export directory {}", request.out_dir.display()))?;
    let written = write_new_file(&photo_path, &photo.bytes).and_then(|()| {
        write_new_file(&video_path, &video.bytes).inspect_err(|_| {
            let _ = fs::remove_file(&photo_path);
        })
    });
    if written.is_err() {
        let _ = fs::remove_dir(&request.out_dir);
    }
    written?;

    Ok(ExportResult {
        photo_path,
        video_path,
    })
}

/// Extract the primary photo. A missing target preserves the original bytes.
pub fn export_photo(
    asset: &LivePhotoFile,
    target: Option<PhotoFormat>,
) -> Result<ExportedMedia<'_, PhotoFormat>> {
    let photo = asset
        .get_photo()
        .context("livephoto does not contain a photo payload")?;
    let input = PhotoFormat::from_mime(&asset.manifest.photo_mime)
        .context("manifest photo_mime is not a supported photo format")?;
    let (format, bytes) = match target {
        Some(output) => {
            let converted = convert_photo(PhotoConvertRequest {
                input,
                output,
                source: &photo.payload,
            })?;
            (converted.format, Cow::Owned(converted.bytes))
        }
        None => (input, Cow::Borrowed(photo.payload.as_slice())),
    };
    Ok(ExportedMedia { format, bytes })
}

/// Extract the primary video. A missing target preserves the original bytes.
pub fn export_video(
    asset: &LivePhotoFile,
    target: Option<VideoFormat>,
) -> Result<ExportedMedia<'_, VideoFormat>> {
    let video = asset
        .get_video()
        .context("livephoto does not contain a video payload")?;
    let input = VideoFormat::from_mime(&asset.manifest.video_mime)
        .context("manifest video_mime is not a supported video format")?;
    let (format, bytes) = match target {
        Some(output) => {
            let converted = convert_video(VideoConvertRequest {
                input,
                output,
                source: &video.payload,
            })?;
            (converted.format, Cow::Owned(converted.bytes))
        }
        None => (input, Cow::Borrowed(video.payload.as_slice())),
    };
    Ok(ExportedMedia { format, bytes })
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::create_new(path).with_context(|| format!("create {}", path.display()))?;
    let written = file.write_all(bytes);
    drop(file);
    written
        .inspect_err(|_| {
            let _ = fs::remove_file(path);
        })
        .with_context(|| format!("write {}", path.display()))
}
