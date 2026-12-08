use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use livephoto_toolkit::{
    ExportRequest, InspectRequest, PackRequest, PhotoFormat, UnpackRequest, VideoFormat,
    export_livephoto, export_photo, export_video, inspect_livephoto, pack_livephoto,
    unpack_livephoto,
};

#[derive(Debug, Parser)]
#[command(name = "livephoto")]
#[command(about = "Pack, inspect, unpack, and export .livephoto files")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Pack(Box<PackArgs>),
    Inspect(Box<InspectArgs>),
    Unpack(Box<UnpackArgs>),
    Export(Box<ExportArgs>),
    Convert(Box<ConvertArgs>),
}

#[derive(Debug, clap::Args)]
struct PackArgs {
    #[arg(long)]
    manifest: PathBuf,
    #[arg(long)]
    photo: PathBuf,
    #[arg(long)]
    video: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long)]
    thumbnail: Option<PathBuf>,
    #[arg(long)]
    exif_raw: Option<PathBuf>,
    #[arg(long)]
    xmp: Option<PathBuf>,
    #[arg(long)]
    apple_bridge_json: Option<PathBuf>,
    #[arg(long)]
    android_bridge_json: Option<PathBuf>,
    #[arg(long)]
    no_crc32c: bool,
}

#[derive(Debug, clap::Args)]
struct InspectArgs {
    file: PathBuf,
    #[arg(long)]
    recovery: bool,
    #[arg(long)]
    no_verify_checksums: bool,
}

#[derive(Debug, clap::Args)]
struct UnpackArgs {
    file: PathBuf,
    #[arg(long)]
    out_dir: PathBuf,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ConvertPhotoFormat {
    Jpeg,
    Png,
    Webp,
}

impl From<ConvertPhotoFormat> for PhotoFormat {
    fn from(value: ConvertPhotoFormat) -> Self {
        match value {
            ConvertPhotoFormat::Jpeg => PhotoFormat::Jpeg,
            ConvertPhotoFormat::Png => PhotoFormat::Png,
            ConvertPhotoFormat::Webp => PhotoFormat::Webp,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ConvertVideoFormat {
    Mp4,
}

impl From<ConvertVideoFormat> for VideoFormat {
    fn from(value: ConvertVideoFormat) -> Self {
        match value {
            ConvertVideoFormat::Mp4 => VideoFormat::Mp4,
        }
    }
}

#[derive(Debug, clap::Args)]
struct ExportArgs {
    file: PathBuf,
    /// New directory for the exported photo and video.
    #[arg(long)]
    out_dir: PathBuf,
    #[arg(long, value_enum)]
    photo_format: Option<ConvertPhotoFormat>,
    #[arg(long, value_enum)]
    video_format: Option<ConvertVideoFormat>,
}

#[derive(Debug, clap::Args)]
struct ConvertArgs {
    file: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, value_enum, conflicts_with = "video_format")]
    photo_format: Option<ConvertPhotoFormat>,
    #[arg(long, value_enum, conflicts_with = "photo_format")]
    video_format: Option<ConvertVideoFormat>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Pack(args) => {
            let PackArgs {
                manifest,
                photo,
                video,
                out,
                thumbnail,
                exif_raw,
                xmp,
                apple_bridge_json,
                android_bridge_json,
                no_crc32c,
            } = *args;
            let result = pack_livephoto(PackRequest {
                manifest,
                photo,
                video,
                out,
                thumbnail,
                exif_raw,
                xmp,
                apple_bridge_json,
                android_bridge_json,
                emit_crc32c: !no_crc32c,
            })?;
            println!("wrote {}", result.output_path.display());
        }
        Command::Inspect(args) => {
            let InspectArgs {
                file,
                recovery,
                no_verify_checksums,
            } = *args;
            let display_file = file.clone();
            let result = inspect_livephoto(InspectRequest {
                file,
                recovery,
                verify_checksums: !no_verify_checksums,
            })?;
            let parsed = result.parsed;
            let report = result.report;
            println!("file: {}", display_file.display());
            println!("header: {:?}", parsed.header);
            println!("manifest:");
            println!("{}", serde_json::to_string_pretty(&parsed.manifest)?);
            println!("chunks:");
            for chunk in &parsed.chunks {
                println!(
                    "  id={} type={} offset={} stored_length={} flags={:#x}",
                    chunk.header.chunk_id,
                    String::from_utf8_lossy(&chunk.header.chunk_type),
                    chunk.file_offset,
                    chunk.header.stored_length,
                    chunk.header.flags
                );
            }
            if report.is_clean() {
                println!("conformance: clean");
            } else {
                println!("conformance issues:");
                for issue in report.issues {
                    println!("  {}: {}", issue.code, issue.message);
                }
            }
        }
        Command::Unpack(args) => {
            let UnpackArgs { file, out_dir } = *args;
            let display_file = file.clone();
            let result = unpack_livephoto(UnpackRequest { file, out_dir })?;
            if result.report.is_clean() {
                println!(
                    "unpacked {} to {}",
                    display_file.display(),
                    result.output_dir.display()
                );
            } else {
                println!(
                    "unpacked {} to {} with {} conformance issue(s)",
                    display_file.display(),
                    result.output_dir.display(),
                    result.report.issues.len()
                );
            }
        }
        Command::Export(args) => {
            let result = export_livephoto(ExportRequest {
                file: args.file,
                out_dir: args.out_dir,
                photo_format: args.photo_format.map(Into::into),
                video_format: args.video_format.map(Into::into),
            })?;
            println!("exported photo to {}", result.photo_path.display());
            println!("exported video to {}", result.video_path.display());
        }
        Command::Convert(args) => {
            let ConvertArgs {
                file,
                out,
                photo_format,
                video_format,
            } = *args;
            let display_file = file.clone();
            let result = inspect_livephoto(InspectRequest {
                file,
                recovery: false,
                verify_checksums: true,
            })?;
            let parsed = result.parsed;
            match (photo_format, video_format) {
                (Some(photo_format), None) => {
                    let converted = export_photo(&parsed, Some(photo_format.into()))?;
                    std::fs::write(&out, converted.bytes)
                        .with_context(|| format!("write {}", out.display()))?;
                    println!(
                        "converted photo from {} to {} as {}",
                        display_file.display(),
                        out.display(),
                        converted.format.canonical_mime()
                    );
                }
                (None, Some(video_format)) => {
                    let converted = export_video(&parsed, Some(video_format.into()))?;
                    std::fs::write(&out, converted.bytes)
                        .with_context(|| format!("write {}", out.display()))?;
                    println!(
                        "converted video from {} to {} as {}",
                        display_file.display(),
                        out.display(),
                        converted.format.canonical_mime()
                    );
                }
                (Some(_), Some(_)) => bail!("specify only one of --photo-format or --video-format"),
                (None, None) => bail!("specify one of --photo-format or --video-format"),
            }
        }
    }
    Ok(())
}
