use std::fs;
use std::io::{Cursor, Seek, SeekFrom, Write};
use std::sync::{Arc, Mutex, PoisonError};

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use oxideav_core::{CodecId, CodecParameters, Packet, StreamInfo, TimeBase, WriteSeek};

use super::{
    MediaError, PhotoConvertRequest, PhotoFormat, VideoConvertRequest, VideoFormat, convert_photo,
    convert_video, supported_photo_conversion_formats, supported_video_conversion_formats,
};

#[test]
fn reports_supported_phase_one_photo_conversion_formats() {
    assert_eq!(
        supported_photo_conversion_formats(),
        &[PhotoFormat::Jpeg, PhotoFormat::Png, PhotoFormat::Webp]
    );
}

#[test]
fn reports_supported_phase_one_video_conversion_formats() {
    assert_eq!(supported_video_conversion_formats(), &[VideoFormat::Mp4]);
}

#[test]
fn passthrough_convertible_photo_keeps_original_bytes() {
    let source = b"photo-bytes";
    let output = convert_photo(PhotoConvertRequest {
        input: PhotoFormat::Jpeg,
        output: PhotoFormat::Jpeg,
        source,
    })
    .unwrap();
    assert_eq!(output.format, PhotoFormat::Jpeg);
    assert_eq!(output.bytes, source);
    assert!(!output.transcoded);
}

#[test]
fn reject_passthrough_for_non_convertible_photo_output() {
    let error = convert_photo(PhotoConvertRequest {
        input: PhotoFormat::Heic,
        output: PhotoFormat::Heic,
        source: b"photo-bytes",
    })
    .unwrap_err();
    assert_eq!(
        error,
        MediaError::UnsupportedPhotoConversionFormat {
            format: PhotoFormat::Heic,
        }
    );
}

#[test]
fn reject_non_convertible_video_output() {
    let error = convert_video(VideoConvertRequest {
        input: VideoFormat::QuickTime,
        output: VideoFormat::QuickTime,
        source: b"video-bytes",
    })
    .unwrap_err();
    assert_eq!(
        error,
        MediaError::UnsupportedVideoConversionFormat {
            format: VideoFormat::QuickTime,
        }
    );
}

#[test]
fn reject_unsupported_video_input_format() {
    let error = convert_video(VideoConvertRequest {
        input: VideoFormat::WebM,
        output: VideoFormat::Mp4,
        source: b"video-bytes",
    })
    .unwrap_err();
    assert_eq!(
        error,
        MediaError::UnsupportedVideoInputFormat {
            format: VideoFormat::WebM,
        }
    );
}

#[test]
fn passthrough_mp4_video_conversion_keeps_original_bytes() {
    let source = b"video-bytes";
    let output = convert_video(VideoConvertRequest {
        input: VideoFormat::Mp4,
        output: VideoFormat::Mp4,
        source,
    })
    .unwrap();
    assert_eq!(output.format, VideoFormat::Mp4);
    assert_eq!(output.bytes, source);
    assert!(!output.transcoded);
}

#[test]
fn converts_quicktime_video_to_mp4() {
    let mov = tiny_mjpeg_mov_bytes();
    let output = convert_video(VideoConvertRequest {
        input: VideoFormat::QuickTime,
        output: VideoFormat::Mp4,
        source: &mov,
    })
    .unwrap();
    assert_eq!(output.format, VideoFormat::Mp4);
    assert!(output.transcoded);
    assert!(output.bytes.len() > 12);
    assert_eq!(&output.bytes[4..8], b"ftyp");
    assert_eq!(&output.bytes[8..12], b"mp42");
}

#[test]
fn pure_rust_backend_converts_jpeg_to_png() {
    let source = tiny_image_bytes(ImageFormat::Jpeg);
    let output = convert_photo(PhotoConvertRequest {
        input: PhotoFormat::Jpeg,
        output: PhotoFormat::Png,
        source: &source,
    })
    .unwrap();
    assert_eq!(output.format, PhotoFormat::Png);
    assert!(output.transcoded);
    assert!(output.bytes.starts_with(b"\x89PNG\r\n\x1A\n"));
}

#[test]
fn pure_rust_backend_converts_png_to_webp() {
    let source = tiny_image_bytes(ImageFormat::Png);
    let output = convert_photo(PhotoConvertRequest {
        input: PhotoFormat::Png,
        output: PhotoFormat::Webp,
        source: &source,
    })
    .unwrap();
    assert_eq!(output.format, PhotoFormat::Webp);
    assert!(output.transcoded);
    assert!(output.bytes.starts_with(b"RIFF"));
}

#[test]
fn invalid_heic_bytes_return_decode_failure() {
    let error = convert_photo(PhotoConvertRequest {
        input: PhotoFormat::Heic,
        output: PhotoFormat::Jpeg,
        source: b"not-a-heic-file",
    })
    .unwrap_err();
    match error {
        MediaError::PhotoDecodeFailure(message) => {
            assert!(!message.is_empty());
        }
        other => panic!("expected PhotoDecodeFailure, got {other:?}"),
    }
}

#[test]
fn avif_input_is_rejected_in_phase_one() {
    let error = convert_photo(PhotoConvertRequest {
        input: PhotoFormat::Avif,
        output: PhotoFormat::Jpeg,
        source: b"unused",
    })
    .unwrap_err();
    assert_eq!(
        error,
        MediaError::UnsupportedPhotoInputFormat {
            format: PhotoFormat::Avif,
        }
    );
}

#[test]
fn real_heic_fixture_converts_when_available() {
    let Ok(path) = std::env::var("LIVEPHOTO_HEIC_SAMPLE") else {
        return;
    };
    let source = fs::read(path).unwrap();
    let output = convert_photo(PhotoConvertRequest {
        input: PhotoFormat::Heic,
        output: PhotoFormat::Jpeg,
        source: &source,
    })
    .unwrap();
    assert_eq!(output.format, PhotoFormat::Jpeg);
    assert!(!output.bytes.is_empty());
}

fn tiny_image_bytes(format: ImageFormat) -> Vec<u8> {
    let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 2, Rgba([16, 32, 64, 255])));
    let mut cursor = Cursor::new(Vec::new());
    image.write_to(&mut cursor, format).unwrap();
    cursor.into_inner()
}

fn tiny_mjpeg_mov_bytes() -> Vec<u8> {
    let jpeg_bytes = tiny_image_bytes(ImageFormat::Jpeg);
    let mut params = CodecParameters::video(CodecId::new("mjpeg"));
    params.width = Some(2);
    params.height = Some(2);
    let stream = StreamInfo {
        index: 0,
        time_base: TimeBase::new(1, 30),
        duration: None,
        start_time: Some(0),
        params,
    };

    let output = TestWriteCursor::default();
    let writer: Box<dyn WriteSeek> = Box::new(output.clone());
    let mut muxer = oxideav_mp4::muxer::open_mov(writer, std::slice::from_ref(&stream)).unwrap();
    muxer.write_header().unwrap();

    let mut packet = Packet::new(0, stream.time_base, jpeg_bytes);
    packet.pts = Some(0);
    packet.duration = Some(1);
    packet.flags.keyframe = true;
    muxer.write_packet(&packet).unwrap();
    muxer.write_trailer().unwrap();
    drop(muxer);

    output.into_bytes()
}

#[derive(Clone, Default)]
struct TestWriteCursor {
    inner: Arc<Mutex<Cursor<Vec<u8>>>>,
}

impl TestWriteCursor {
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

impl Write for TestWriteCursor {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.inner.lock().map_err(test_lock_error)?.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.lock().map_err(test_lock_error)?.flush()
    }
}

impl Seek for TestWriteCursor {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.inner.lock().map_err(test_lock_error)?.seek(pos)
    }
}

fn test_lock_error<T>(_: PoisonError<T>) -> std::io::Error {
    std::io::Error::other("test write cursor lock poisoned")
}
