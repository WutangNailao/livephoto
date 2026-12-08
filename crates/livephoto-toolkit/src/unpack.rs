use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use livephoto_format::{ReaderOptions, ValidationReport, inspect_file};

#[derive(Debug, Clone)]
pub struct UnpackRequest {
    pub file: PathBuf,
    pub out_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct UnpackResult {
    pub output_dir: PathBuf,
    pub report: ValidationReport,
}

pub fn unpack_livephoto(request: UnpackRequest) -> Result<UnpackResult> {
    let (parsed, report) = inspect_file(&request.file, ReaderOptions::default())?;
    fs::create_dir_all(&request.out_dir)?;
    fs::write(
        request.out_dir.join("manifest.json"),
        serde_json::to_vec_pretty(&parsed.manifest)?,
    )?;
    if let Some(photo) = parsed.get_photo() {
        fs::write(request.out_dir.join("photo.bin"), &photo.payload)?;
    }
    if let Some(video) = parsed.get_video() {
        fs::write(request.out_dir.join("video.bin"), &video.payload)?;
    }
    let asset_like = parsed.to_asset();
    for (index, (kind, flags, payload)) in asset_like.optional_chunks.iter().enumerate() {
        let name = format!(
            "{index:02}_{}_flags_{flags:x}.bin",
            String::from_utf8_lossy(&kind.as_bytes())
        );
        fs::write(request.out_dir.join(name), payload)?;
    }

    Ok(UnpackResult {
        output_dir: request.out_dir,
        report,
    })
}
