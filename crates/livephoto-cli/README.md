# livephoto-cli

`livephoto-cli` is the command-line tool for packing, inspecting, unpacking, and exporting `.livephoto` files.

For the Chinese version of this document, see [README.zh-CN.md](./README.zh-CN.md).

It currently provides 5 subcommands:

- `pack`: package a manifest, cover image, motion video, and optional metadata into a `.livephoto` file
- `inspect`: read and print the header, manifest, and chunk list of a `.livephoto` file
- `unpack`: extract a `.livephoto` file into a directory
- `export`: export the photo and video with independently selectable formats
- `convert`: convert the photo or video payload stored in a `.livephoto` file

## Usage

Run from the repository root:

```bash
cd /Users/nailao/Code/livephoto
cargo run -p livephoto-cli -- --help
```

If you want to install it as a local command:

```bash
cd /Users/nailao/Code/livephoto
cargo install --path crates/livephoto-cli
```

Then run:

```bash
livephoto-cli --help
```

## Command Summary

```bash
livephoto-cli pack [OPTIONS] --manifest <MANIFEST> --photo <PHOTO> --video <VIDEO> --out <OUT>
livephoto-cli inspect [OPTIONS] <FILE>
livephoto-cli unpack --out-dir <OUT_DIR> <FILE>
livephoto-cli export --out-dir <OUT_DIR> [--photo-format <PHOTO_FORMAT>] [--video-format <VIDEO_FORMAT>] <FILE>
livephoto-cli convert --out <OUT> (--photo-format <PHOTO_FORMAT> | --video-format <VIDEO_FORMAT>) <FILE>
```

## pack

Packages source assets into a `.livephoto` file.

### Minimal Example

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  pack \
  --manifest /path/to/manifest.json \
  --photo /path/to/photo.heic \
  --video /path/to/video.mov \
  --out /path/to/output.livephoto
```

On success:

```text
wrote /path/to/output.livephoto
```

### Arguments

- `--manifest <MANIFEST>`: manifest JSON file
- `--photo <PHOTO>`: cover image file
- `--video <VIDEO>`: motion video file
- `--out <OUT>`: output `.livephoto` path
- `--thumbnail <THUMBNAIL>`: optional thumbnail file
- `--exif-raw <EXIF_RAW>`: optional raw EXIF data file
- `--xmp <XMP>`: optional XMP data file
- `--apple-bridge-json <APPLE_BRIDGE_JSON>`: optional Apple bridge JSON
- `--android-bridge-json <ANDROID_BRIDGE_JSON>`: optional Android bridge JSON
- `--no-crc32c`: disable CRC32C emission

### Minimal Manifest Example

This manifest is enough for `pack`:

```json
{
  "schema": "livephoto/v1",
  "asset_id": "demo-asset-001",
  "created_at_ms": 1710000000000,
  "duration_ms": 1500,
  "width": 3024,
  "height": 4032,
  "cover_timestamp_ms": 0,
  "photo_chunk_id": 2,
  "video_chunk_id": 3,
  "photo_mime": "image/heic",
  "video_mime": "video/quicktime",
  "has_audio": false,
  "playback": {
    "autoplay": false,
    "loop": false,
    "bounce": false,
    "muted_by_default": false,
    "return_to_cover": true,
    "hold_last_frame": false
  }
}
```

Notes:

- `schema` must be `livephoto/v1`
- `asset_id` must not be empty
- `duration_ms`, `width`, and `height` must be greater than 0
- `cover_timestamp_ms` must not exceed `duration_ms`
- supported `photo_mime` values are `image/jpeg`, `image/heic`, `image/heif`, `image/avif`, `image/png`, and `image/webp`
- supported `video_mime` values are `video/mp4`, `video/quicktime`, and `video/webm`
- `photo_chunk_id` and `video_chunk_id` only need to be different in the template; the writer rewrites them during packing

### Optional Bridge JSON

The JSON structure for `--apple-bridge-json`:

```json
{
  "asset_identifier": "A1B2C3D4",
  "still_image_time_ms": 0
}
```

The JSON structure for `--android-bridge-json`:

```json
{
  "presentation_timestamp_us": 0,
  "xmp_format": "motion_photo_v1",
  "primary_image_role": "primary",
  "embedded_video_role": "motion"
}
```

## inspect

Reads a `.livephoto` file and prints the parsed result.

### Basic Example

```bash
cd /Users/nailao/Code/livephoto
cargo run -p livephoto-cli -- inspect /path/to/output.livephoto
```

The output includes:

- file path
- debug-formatted header
- pretty-printed manifest JSON
- chunk list
- conformance results

### Options

- `--recovery`: scan chunks in recovery mode if TOC parsing fails
- `--no-verify-checksums`: skip checksum verification

## unpack

Extracts a `.livephoto` file into a target directory.

### Basic Example

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  unpack \
  /path/to/output.livephoto \
  --out-dir /path/to/unpacked
```

Normal output:

```text
unpacked /path/to/output.livephoto to /path/to/unpacked
```

If conformance issues are present, the command still tries to unpack and reports the issue count.

### Extracted Files

The current implementation writes:

- `manifest.json`
- `photo.bin`
- `video.bin`
- optional chunks using names like `00_THMB_flags_0.bin`

Notes:

- `unpack` does not currently restore original file extensions from MIME types
- image, video, and optional chunks are written as raw binary files

## export

Export the photo and video together into a new directory:

```bash
cargo run -p livephoto-cli -- export input.livephoto \
  --out-dir exported --photo-format jpeg --video-format mp4
```

The files are named `photo` and `video`, with extensions matching the exported formats. Both format options are optional; omitting one preserves the corresponding original payload. The output directory must not exist, and its parent directory must exist. The target format choices are the same as for `convert`.

## convert

Converts and exports one media file from a `.livephoto`, with an explicit output path.

### Basic Example

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  convert \
  /path/to/input.livephoto \
  --photo-format jpeg \
  --out /path/to/output.jpg
```

On success:

```text
converted photo from /path/to/input.livephoto to /path/to/output.jpg as image/jpeg
```

Video conversion example:

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  convert \
  /path/to/input.livephoto \
  --video-format mp4 \
  --out /path/to/output.mp4
```

### Arguments

- `<FILE>`: source `.livephoto` file
- `--photo-format <PHOTO_FORMAT>`: target photo conversion format, one of `jpeg`, `png`, `webp`
- `--video-format <VIDEO_FORMAT>`: target video conversion format, currently only `mp4`
- `--out <OUT>`: output media path

### Notes

- specify exactly one of `--photo-format` or `--video-format`
- supported photo inputs are HEIC, HEIF, JPEG, PNG, and WebP
- supported video conversion is currently `mov -> mp4` plus `mp4 -> mp4` passthrough

## Related Documents

- Repository overview: [../../README.md](../../README.md)
- Format specification: [../../docs/livephoto-format-v1.md](../../docs/livephoto-format-v1.md)
- Rust toolkit: [../livephoto-toolkit/src/lib.rs](../livephoto-toolkit/src/lib.rs)
