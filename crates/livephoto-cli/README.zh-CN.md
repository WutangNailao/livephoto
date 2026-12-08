# livephoto-cli

`livephoto-cli` 是用于打包、检查、解包和导出 `.livephoto` 的命令行工具。

英文版文档见 [README.md](./README.md)。

当前支持 5 个子命令：

- `pack`：把 manifest、封面图、视频和可选元数据打包成 `.livephoto`
- `inspect`：读取并打印 `.livephoto` 的头信息、manifest 和 chunk 列表
- `unpack`：把 `.livephoto` 解包到目录
- `export`：导出照片和视频，可分别指定目标格式
- `convert`：把 `.livephoto` 里的图片或视频 payload 转化为其他格式

## 运行方式

在仓库根目录运行：

```bash
cd /Users/nailao/Code/livephoto
cargo run -p livephoto-cli -- --help
```

如果想单独安装成本地命令：

```bash
cd /Users/nailao/Code/livephoto
cargo install --path crates/livephoto-cli
```

安装后可直接执行：

```bash
livephoto-cli --help
```

## 命令概览

```bash
livephoto-cli pack [OPTIONS] --manifest <MANIFEST> --photo <PHOTO> --video <VIDEO> --out <OUT>
livephoto-cli inspect [OPTIONS] <FILE>
livephoto-cli unpack --out-dir <OUT_DIR> <FILE>
livephoto-cli export --out-dir <OUT_DIR> [--photo-format <PHOTO_FORMAT>] [--video-format <VIDEO_FORMAT>] <FILE>
livephoto-cli convert --out <OUT> (--photo-format <PHOTO_FORMAT> | --video-format <VIDEO_FORMAT>) <FILE>
```

## pack

把素材打包成 `.livephoto` 文件。

### 最小示例

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  pack \
  --manifest /path/to/manifest.json \
  --photo /path/to/photo.heic \
  --video /path/to/video.mov \
  --out /path/to/output.livephoto
```

成功后会输出：

```text
wrote /path/to/output.livephoto
```

### 参数

- `--manifest <MANIFEST>`：manifest JSON 文件
- `--photo <PHOTO>`：封面图文件
- `--video <VIDEO>`：动态视频文件
- `--out <OUT>`：输出的 `.livephoto` 文件路径
- `--thumbnail <THUMBNAIL>`：可选缩略图文件
- `--exif-raw <EXIF_RAW>`：可选 EXIF 原始数据文件
- `--xmp <XMP>`：可选 XMP 数据文件
- `--apple-bridge-json <APPLE_BRIDGE_JSON>`：可选 Apple bridge JSON
- `--android-bridge-json <ANDROID_BRIDGE_JSON>`：可选 Android bridge JSON
- `--no-crc32c`：不写入 CRC32C 校验

### 最小 manifest 示例

下面这个示例足够用于 `pack`：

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

说明：

- `schema` 必须是 `livephoto/v1`
- `asset_id` 不能为空
- `duration_ms`、`width`、`height` 必须大于 0
- `cover_timestamp_ms` 不能大于 `duration_ms`
- `photo_mime` 目前支持 `image/jpeg`、`image/heic`、`image/heif`、`image/avif`、`image/png`、`image/webp`
- `video_mime` 目前支持 `video/mp4`、`video/quicktime`、`video/webm`
- `photo_chunk_id` 和 `video_chunk_id` 在模板里只需要是两个不同的值；实际打包时会由 writer 重写

### 可选 bridge JSON

`--apple-bridge-json` 对应的 JSON 结构：

```json
{
  "asset_identifier": "A1B2C3D4",
  "still_image_time_ms": 0
}
```

`--android-bridge-json` 对应的 JSON 结构：

```json
{
  "presentation_timestamp_us": 0,
  "xmp_format": "motion_photo_v1",
  "primary_image_role": "primary",
  "embedded_video_role": "motion"
}
```

## inspect

读取 `.livephoto` 文件并打印解析结果。

### 基本用法

```bash
cd /Users/nailao/Code/livephoto
cargo run -p livephoto-cli -- inspect /path/to/output.livephoto
```

输出内容包括：

- 文件路径
- header 调试信息
- 格式化后的 manifest JSON
- chunk 列表
- conformance 检查结果

### 可选参数

- `--recovery`：TOC 解析失败时启用恢复模式扫描 chunk
- `--no-verify-checksums`：跳过 checksum 校验

## unpack

把 `.livephoto` 文件解包到指定目录。

### 基本用法

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  unpack \
  /path/to/output.livephoto \
  --out-dir /path/to/unpacked
```

正常情况下会输出：

```text
unpacked /path/to/output.livephoto to /path/to/unpacked
```

如果存在一致性问题，会输出 issue 数量，但仍然会尽可能完成解包。

### 解包后的文件

当前实现会写出这些文件：

- `manifest.json`
- `photo.bin`
- `video.bin`
- 可选 chunk 会按 `00_THMB_flags_0.bin` 这类格式输出

注意：

- 当前 `unpack` 不会根据 MIME 自动恢复原始扩展名，图片和视频固定写成 `.bin`
- 可选 chunk 也按二进制文件直接落盘

## export

将照片和视频同时导出到一个新目录：

```bash
cargo run -p livephoto-cli -- export input.livephoto \
  --out-dir exported --photo-format jpeg --video-format mp4
```

输出文件以 `photo` 和 `video` 命名，扩展名根据实际导出格式确定。`--photo-format` 和 `--video-format` 均可省略，省略哪一个就原样导出对应的素材。输出目录不能已存在，且父目录必须已存在。可选的转换格式与 `convert` 相同。

## convert

只转换并导出 `.livephoto` 中的照片或视频，适合需要指定单个输出文件路径时使用。

### 基本用法

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  convert \
  /path/to/input.livephoto \
  --photo-format jpeg \
  --out /path/to/output.jpg
```

成功后会输出：

```text
converted photo from /path/to/input.livephoto to /path/to/output.jpg as image/jpeg
```

视频转化示例：

```bash
cd /Users/nailao/Code/livephoto

cargo run -p livephoto-cli -- \
  convert \
  /path/to/input.livephoto \
  --video-format mp4 \
  --out /path/to/output.mp4
```

### 参数

- `<FILE>`：输入 `.livephoto` 文件
- `--photo-format <PHOTO_FORMAT>`：目标图片转化格式，支持 `jpeg`、`png`、`webp`
- `--video-format <VIDEO_FORMAT>`：目标视频转化格式，目前只支持 `mp4`
- `--out <OUT>`：输出媒体路径

### 说明

- 必须且只能指定一个：`--photo-format` 或 `--video-format`
- 图片转换支持 HEIC、HEIF、JPEG、PNG 和 WebP 输入
- 视频转换支持 MOV 重新封装为 MP4（不重新编码），以及 MP4 透传

## 相关文档

- 仓库总览：[../../README.md](../../README.md)
- 格式规范：[../../docs/livephoto-format-v1.md](../../docs/livephoto-format-v1.md)
- Rust 工具库：[../livephoto-toolkit/src/lib.rs](../livephoto-toolkit/src/lib.rs)
