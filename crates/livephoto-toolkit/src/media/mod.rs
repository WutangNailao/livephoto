mod pure_rust;

use livephoto_format::{PhotoFormat, VideoFormat};

use thiserror::Error;

const SUPPORTED_PHOTO_CONVERSION_FORMATS: [PhotoFormat; 3] =
    [PhotoFormat::Jpeg, PhotoFormat::Png, PhotoFormat::Webp];
const SUPPORTED_VIDEO_CONVERSION_FORMATS: [VideoFormat; 1] = [VideoFormat::Mp4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhotoConvertRequest<'a> {
    pub input: PhotoFormat,
    pub output: PhotoFormat,
    pub source: &'a [u8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhotoConvertOutput {
    pub format: PhotoFormat,
    pub bytes: Vec<u8>,
    pub transcoded: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoConvertRequest<'a> {
    pub input: VideoFormat,
    pub output: VideoFormat,
    pub source: &'a [u8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoConvertOutput {
    pub format: VideoFormat,
    pub bytes: Vec<u8>,
    pub transcoded: bool,
}

fn supported_photo_conversion_formats() -> &'static [PhotoFormat] {
    &SUPPORTED_PHOTO_CONVERSION_FORMATS
}

fn supported_video_conversion_formats() -> &'static [VideoFormat] {
    &SUPPORTED_VIDEO_CONVERSION_FORMATS
}

pub fn convert_photo(request: PhotoConvertRequest<'_>) -> Result<PhotoConvertOutput, MediaError> {
    validate_supported_photo_conversion_output(request.output)?;
    if !supports_phase_one_photo_conversion_input(request.input) {
        return Err(MediaError::UnsupportedPhotoInputFormat {
            format: request.input,
        });
    }
    if request.input == request.output {
        return Ok(PhotoConvertOutput {
            format: request.output,
            bytes: request.source.to_vec(),
            transcoded: false,
        });
    }
    let bytes = pure_rust::convert_photo_bytes(request)?;
    if bytes.is_empty() {
        return Err(MediaError::EmptyPhotoConversionOutput {
            output: request.output,
        });
    }
    Ok(PhotoConvertOutput {
        format: request.output,
        bytes,
        transcoded: true,
    })
}

pub fn convert_video(request: VideoConvertRequest<'_>) -> Result<VideoConvertOutput, MediaError> {
    validate_supported_video_conversion_output(request.output)?;
    if !supports_phase_one_video_conversion_input(request.input) {
        return Err(MediaError::UnsupportedVideoInputFormat {
            format: request.input,
        });
    }
    if request.input == request.output {
        return Ok(VideoConvertOutput {
            format: request.output,
            bytes: request.source.to_vec(),
            transcoded: false,
        });
    }
    let bytes = pure_rust::convert_video_bytes(request)?;
    if bytes.is_empty() {
        return Err(MediaError::EmptyVideoConversionOutput {
            output: request.output,
        });
    }
    Ok(VideoConvertOutput {
        format: request.output,
        bytes,
        transcoded: true,
    })
}

pub(crate) fn validate_supported_photo_conversion_output(
    format: PhotoFormat,
) -> Result<(), MediaError> {
    if is_supported_photo_conversion_output(format) {
        Ok(())
    } else {
        Err(MediaError::UnsupportedPhotoConversionFormat { format })
    }
}

pub(crate) fn is_supported_photo_conversion_output(format: PhotoFormat) -> bool {
    supported_photo_conversion_formats().contains(&format)
}

pub(crate) fn supports_phase_one_photo_conversion_input(format: PhotoFormat) -> bool {
    matches!(
        format,
        PhotoFormat::Heic
            | PhotoFormat::Heif
            | PhotoFormat::Jpeg
            | PhotoFormat::Png
            | PhotoFormat::Webp
    )
}

pub(crate) fn validate_supported_video_conversion_output(
    format: VideoFormat,
) -> Result<(), MediaError> {
    if is_supported_video_conversion_output(format) {
        Ok(())
    } else {
        Err(MediaError::UnsupportedVideoConversionFormat { format })
    }
}

pub(crate) fn is_supported_video_conversion_output(format: VideoFormat) -> bool {
    supported_video_conversion_formats().contains(&format)
}

pub(crate) fn supports_phase_one_video_conversion_input(format: VideoFormat) -> bool {
    matches!(format, VideoFormat::Mp4 | VideoFormat::QuickTime)
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MediaError {
    #[error(
        "photo conversion output format `{mime}` is not supported in phase 1",
        mime = format.canonical_mime()
    )]
    UnsupportedPhotoConversionFormat { format: PhotoFormat },
    #[error(
        "photo conversion input format `{mime}` is not supported in phase 1",
        mime = format.canonical_mime()
    )]
    UnsupportedPhotoInputFormat { format: PhotoFormat },
    #[error(
        "video conversion output format `{mime}` is not supported in phase 1",
        mime = format.canonical_mime()
    )]
    UnsupportedVideoConversionFormat { format: VideoFormat },
    #[error(
        "video conversion input format `{mime}` is not supported in phase 1",
        mime = format.canonical_mime()
    )]
    UnsupportedVideoInputFormat { format: VideoFormat },
    #[error("photo decode failure: {0}")]
    PhotoDecodeFailure(String),
    #[error("video decode failure: {0}")]
    VideoDecodeFailure(String),
    #[error(
        "photo encode failure for {output_mime}: {message}",
        output_mime = output.canonical_mime()
    )]
    PhotoEncodeFailure {
        output: PhotoFormat,
        message: String,
    },
    #[error(
        "video encode failure for {output_mime}: {message}",
        output_mime = output.canonical_mime()
    )]
    VideoEncodeFailure {
        output: VideoFormat,
        message: String,
    },
    #[error(
        "photo conversion returned empty output for {output_mime}",
        output_mime = output.canonical_mime()
    )]
    EmptyPhotoConversionOutput { output: PhotoFormat },
    #[error(
        "video conversion returned empty output for {output_mime}",
        output_mime = output.canonical_mime()
    )]
    EmptyVideoConversionOutput { output: VideoFormat },
    #[error("video conversion is not implemented in phase 1")]
    VideoConversionNotImplemented,
}

#[cfg(test)]
mod tests;
