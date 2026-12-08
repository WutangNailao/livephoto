use std::path::PathBuf;

use anyhow::Result;
use livephoto_format::{LivePhotoFile, ReaderOptions, Strictness, ValidationReport, inspect_file};

#[derive(Debug, Clone)]
pub struct InspectRequest {
    pub file: PathBuf,
    pub recovery: bool,
    pub verify_checksums: bool,
}

#[derive(Debug, Clone)]
pub struct InspectResult {
    pub parsed: LivePhotoFile,
    pub report: ValidationReport,
}

pub fn inspect_livephoto(request: InspectRequest) -> Result<InspectResult> {
    let options = ReaderOptions {
        strictness: if request.recovery {
            Strictness::Recovery
        } else {
            Strictness::Strict
        },
        verify_checksums: request.verify_checksums,
        ..ReaderOptions::default()
    };
    let (parsed, report) = inspect_file(&request.file, options)?;
    Ok(InspectResult { parsed, report })
}
