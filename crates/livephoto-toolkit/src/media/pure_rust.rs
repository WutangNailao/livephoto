use std::io::{Cursor, Seek, SeekFrom, Write};
use std::sync::{Arc, Mutex, PoisonError};

use heic::{DecoderConfig, PixelLayout};
use image::{DynamicImage, ImageFormat, RgbaImage};
use oxideav_core::{Error as OxideavError, NullCodecResolver, ReadSeek, WriteSeek};

use super::{
    MediaError, PhotoConvertRequest, PhotoFormat, VideoConvertRequest, VideoFormat,
    supports_phase_one_video_conversion_input, validate_supported_video_conversion_output,
};

pub(crate) fn convert_photo_bytes(request: PhotoConvertRequest<'_>) -> Result<Vec<u8>, MediaError> {
    let image = decode_photo_to_dynamic_image(request.input, request.source)?;
    encode_dynamic_image(&image, request.output)
}

pub(crate) fn convert_video_bytes(request: VideoConvertRequest<'_>) -> Result<Vec<u8>, MediaError> {
    validate_supported_video_conversion_output(request.output)?;
    if !supports_phase_one_video_conversion_input(request.input) {
        return Err(MediaError::UnsupportedVideoInputFormat {
            format: request.input,
        });
    }
    match (request.input, request.output) {
        (VideoFormat::QuickTime, VideoFormat::Mp4) => remux_mp4_family_to_mp4(request.source),
        (VideoFormat::Mp4, VideoFormat::Mp4) => Ok(request.source.to_vec()),
        _ => Err(MediaError::VideoConversionNotImplemented),
    }
}

fn decode_photo_to_dynamic_image(
    input: PhotoFormat,
    source: &[u8],
) -> Result<DynamicImage, MediaError> {
    match input {
        PhotoFormat::Heic | PhotoFormat::Heif => decode_heic_like(source),
        PhotoFormat::Jpeg => load_image_from_memory(source, ImageFormat::Jpeg),
        PhotoFormat::Png => load_image_from_memory(source, ImageFormat::Png),
        PhotoFormat::Webp => load_image_from_memory(source, ImageFormat::WebP),
        PhotoFormat::Avif => Err(MediaError::UnsupportedPhotoInputFormat { format: input }),
    }
}

fn decode_heic_like(source: &[u8]) -> Result<DynamicImage, MediaError> {
    let output = DecoderConfig::new()
        .decode(source, PixelLayout::Rgba8)
        .map_err(|err| MediaError::PhotoDecodeFailure(err.to_string()))?;
    let image = RgbaImage::from_raw(output.width as u32, output.height as u32, output.data)
        .ok_or_else(|| {
            MediaError::PhotoDecodeFailure(
                "decoded HEIC/HEIF buffer dimensions do not match payload length".to_string(),
            )
        })?;
    Ok(DynamicImage::ImageRgba8(image))
}

fn load_image_from_memory(source: &[u8], format: ImageFormat) -> Result<DynamicImage, MediaError> {
    image::load_from_memory_with_format(source, format)
        .map_err(|err| MediaError::PhotoDecodeFailure(err.to_string()))
}

fn encode_dynamic_image(image: &DynamicImage, output: PhotoFormat) -> Result<Vec<u8>, MediaError> {
    super::validate_supported_photo_conversion_output(output)?;
    let output_format = match output {
        PhotoFormat::Jpeg => ImageFormat::Jpeg,
        PhotoFormat::Png => ImageFormat::Png,
        PhotoFormat::Webp => ImageFormat::WebP,
        _ => return Err(MediaError::UnsupportedPhotoConversionFormat { format: output }),
    };
    let mut cursor = Cursor::new(Vec::new());
    image
        .write_to(&mut cursor, output_format)
        .map_err(|err| MediaError::PhotoEncodeFailure {
            output,
            message: err.to_string(),
        })?;
    Ok(cursor.into_inner())
}

fn remux_mp4_family_to_mp4(source: &[u8]) -> Result<Vec<u8>, MediaError> {
    let input: Box<dyn ReadSeek> = Box::new(Cursor::new(source.to_vec()));
    let mut demuxer = oxideav_mp4::demux::open(input, &NullCodecResolver)
        .map_err(|err| MediaError::VideoDecodeFailure(err.to_string()))?;
    let streams = demuxer.streams().to_vec();
    if streams.is_empty() {
        return Err(MediaError::VideoDecodeFailure(
            "no streams found in source video".to_string(),
        ));
    }

    let sink = SharedWriteCursor::default();
    let output: Box<dyn WriteSeek> = Box::new(sink.clone());
    let mut muxer = oxideav_mp4::muxer::open(output, &streams).map_err(|err| {
        MediaError::VideoEncodeFailure {
            output: VideoFormat::Mp4,
            message: err.to_string(),
        }
    })?;
    muxer.write_header().map_err(video_encode_error)?;

    loop {
        match demuxer.next_packet() {
            Ok(packet) => muxer.write_packet(&packet).map_err(video_encode_error)?,
            Err(OxideavError::Eof) => break,
            Err(err) => return Err(MediaError::VideoDecodeFailure(err.to_string())),
        }
    }

    muxer.write_trailer().map_err(video_encode_error)?;
    drop(muxer);
    Ok(sink.into_bytes())
}

fn video_encode_error(err: OxideavError) -> MediaError {
    MediaError::VideoEncodeFailure {
        output: VideoFormat::Mp4,
        message: err.to_string(),
    }
}

#[derive(Clone, Default)]
struct SharedWriteCursor {
    inner: Arc<Mutex<Cursor<Vec<u8>>>>,
}

impl SharedWriteCursor {
    fn into_bytes(self) -> Vec<u8> {
        match Arc::try_unwrap(self.inner) {
            Ok(mutex) => mutex
                .into_inner()
                .unwrap_or_else(PoisonError::into_inner)
                .into_inner(),
            Err(shared) => shared
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get_ref()
                .clone(),
        }
    }
}

impl Write for SharedWriteCursor {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.inner.lock().map_err(lock_error)?.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.lock().map_err(lock_error)?.flush()
    }
}

impl Seek for SharedWriteCursor {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.inner.lock().map_err(lock_error)?.seek(pos)
    }
}

fn lock_error<T>(_: PoisonError<T>) -> std::io::Error {
    std::io::Error::other("shared conversion buffer lock poisoned")
}
