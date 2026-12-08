use std::path::PathBuf;

use livephoto_toolkit::{
    InspectRequest, PackRequest, UnpackRequest, inspect_livephoto as toolkit_inspect_livephoto,
    pack_livephoto as toolkit_pack_livephoto, unpack_livephoto as toolkit_unpack_livephoto,
};
use serde_json::json;

uniffi::include_scaffolding!("livephoto_ios_ffi");

pub struct PackOptions {
    pub manifest_path: String,
    pub photo_path: String,
    pub video_path: String,
    pub output_path: String,
    pub thumbnail_path: Option<String>,
    pub exif_raw_path: Option<String>,
    pub xmp_path: Option<String>,
    pub apple_bridge_json_path: Option<String>,
    pub android_bridge_json_path: Option<String>,
    pub emit_crc32c: bool,
}

pub struct PackResponse {
    pub ok: bool,
    pub error_message: String,
    pub output_path: String,
}

pub struct InspectOptions {
    pub file_path: String,
    pub recovery: bool,
    pub verify_checksums: bool,
}

pub struct InspectResponse {
    pub ok: bool,
    pub error_message: String,
    pub manifest_json: String,
    pub header_json: String,
    pub chunks_json: String,
    pub conformance_json: String,
    pub is_clean: bool,
}

pub struct UnpackOptions {
    pub file_path: String,
    pub output_dir: String,
}

pub struct UnpackResponse {
    pub ok: bool,
    pub error_message: String,
    pub output_dir: String,
    pub conformance_json: String,
    pub is_clean: bool,
}

pub fn pack_livephoto(options: PackOptions) -> PackResponse {
    let output_path = options.output_path.clone();
    let result = toolkit_pack_livephoto(PackRequest {
        manifest: options.manifest_path.into(),
        photo: options.photo_path.into(),
        video: options.video_path.into(),
        out: output_path.clone().into(),
        thumbnail: path_option(options.thumbnail_path),
        exif_raw: path_option(options.exif_raw_path),
        xmp: path_option(options.xmp_path),
        apple_bridge_json: path_option(options.apple_bridge_json_path),
        android_bridge_json: path_option(options.android_bridge_json_path),
        emit_crc32c: options.emit_crc32c,
    });

    match result {
        Ok(result) => PackResponse {
            ok: true,
            error_message: String::new(),
            output_path: result.output_path.display().to_string(),
        },
        Err(err) => PackResponse {
            ok: false,
            error_message: err.to_string(),
            output_path,
        },
    }
}

pub fn inspect_livephoto(options: InspectOptions) -> InspectResponse {
    let result = toolkit_inspect_livephoto(InspectRequest {
        file: options.file_path.into(),
        recovery: options.recovery,
        verify_checksums: options.verify_checksums,
    });

    match result {
        Ok(result) => {
            let parsed = result.parsed;
            let report = result.report;
            let is_clean = report.is_clean();
            InspectResponse {
                ok: true,
                error_message: String::new(),
                manifest_json: stringify_json(serde_json::to_value(&parsed.manifest)),
                header_json: json!({
                    "magic": String::from_utf8_lossy(&parsed.header.magic),
                    "major_version": parsed.header.major_version,
                    "minor_version": parsed.header.minor_version,
                    "header_size": parsed.header.header_size,
                    "flags": parsed.header.flags,
                    "toc_offset": parsed.header.toc_offset,
                    "toc_length": parsed.header.toc_length,
                    "file_size": parsed.header.file_size,
                    "primary_manifest_id": parsed.header.primary_manifest_id,
                })
                .to_string(),
                chunks_json: json!(
                    parsed
                        .chunks
                        .iter()
                        .map(|chunk| json!({
                            "chunk_id": chunk.header.chunk_id,
                            "chunk_type": String::from_utf8_lossy(&chunk.header.chunk_type),
                            "file_offset": chunk.file_offset,
                            "stored_length": chunk.header.stored_length,
                            "flags": chunk.header.flags,
                        }))
                        .collect::<Vec<_>>()
                )
                .to_string(),
                conformance_json: report_json(&report.issues),
                is_clean,
            }
        }
        Err(err) => InspectResponse {
            ok: false,
            error_message: err.to_string(),
            manifest_json: String::new(),
            header_json: String::new(),
            chunks_json: String::new(),
            conformance_json: "[]".to_string(),
            is_clean: false,
        },
    }
}

pub fn unpack_livephoto(options: UnpackOptions) -> UnpackResponse {
    let output_dir = options.output_dir.clone();
    let result = toolkit_unpack_livephoto(UnpackRequest {
        file: options.file_path.into(),
        out_dir: output_dir.clone().into(),
    });

    match result {
        Ok(result) => {
            let is_clean = result.report.is_clean();
            UnpackResponse {
                ok: true,
                error_message: String::new(),
                output_dir: result.output_dir.display().to_string(),
                conformance_json: report_json(&result.report.issues),
                is_clean,
            }
        }
        Err(err) => UnpackResponse {
            ok: false,
            error_message: err.to_string(),
            output_dir,
            conformance_json: "[]".to_string(),
            is_clean: false,
        },
    }
}

fn path_option(path: Option<String>) -> Option<PathBuf> {
    path.filter(|value| !value.is_empty()).map(PathBuf::from)
}

fn report_json(issues: &[livephoto_format::ConformanceIssue]) -> String {
    json!(
        issues
            .iter()
            .map(|issue| json!({
                "code": issue.code,
                "message": issue.message,
            }))
            .collect::<Vec<_>>()
    )
    .to_string()
}

fn stringify_json(result: serde_json::Result<serde_json::Value>) -> String {
    result
        .map(|value| value.to_string())
        .unwrap_or_else(|err| json!({ "error": err.to_string() }).to_string())
}
