#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
IOS_DIR="$ROOT_DIR/bridges/ios"
RUST_CRATE_DIR="$IOS_DIR/Rust"
TARGET_DIR="$ROOT_DIR/target"
ARTIFACTS_DIR="$IOS_DIR/Artifacts"
GENERATED_DIR="$IOS_DIR/generated"
SWIFT_SOURCES_DIR="$IOS_DIR/Sources/LivePhotoKit"
FRAMEWORK_NAME="livephotoFFI"
LIB_NAME="livephoto_ios_ffi"

mkdir -p "$ARTIFACTS_DIR" "$GENERATED_DIR" "$SWIFT_SOURCES_DIR"

rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios

for target in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
  cargo build --locked --manifest-path "$RUST_CRATE_DIR/Cargo.toml" \
    --target-dir "$TARGET_DIR" --release --target "$target"
done

cargo run --locked --manifest-path "$RUST_CRATE_DIR/Cargo.toml" --bin uniffi-bindgen -- \
  generate "$RUST_CRATE_DIR/src/livephoto_ios_ffi.udl" \
  --language swift \
  --out-dir "$GENERATED_DIR"

cp "$GENERATED_DIR/livephoto.swift" "$SWIFT_SOURCES_DIR/livephoto.swift"

rm -rf "$ARTIFACTS_DIR/$FRAMEWORK_NAME.xcframework" "$ARTIFACTS_DIR/ios" "$ARTIFACTS_DIR/ios-simulator"
mkdir -p "$ARTIFACTS_DIR/ios/Headers"
mkdir -p "$ARTIFACTS_DIR/ios-simulator/Headers"

cp "$TARGET_DIR/aarch64-apple-ios/release/lib$LIB_NAME.a" \
  "$ARTIFACTS_DIR/ios/lib$LIB_NAME.a"

lipo -create \
  "$TARGET_DIR/aarch64-apple-ios-sim/release/lib$LIB_NAME.a" \
  "$TARGET_DIR/x86_64-apple-ios/release/lib$LIB_NAME.a" \
  -output "$ARTIFACTS_DIR/ios-simulator/lib$LIB_NAME.a"

cp "$GENERATED_DIR/livephotoFFI.h" "$ARTIFACTS_DIR/ios/Headers/livephotoFFI.h"
cp "$GENERATED_DIR/livephotoFFI.h" "$ARTIFACTS_DIR/ios-simulator/Headers/livephotoFFI.h"
cp "$GENERATED_DIR/livephotoFFI.modulemap" "$ARTIFACTS_DIR/ios/Headers/module.modulemap"
cp "$GENERATED_DIR/livephotoFFI.modulemap" "$ARTIFACTS_DIR/ios-simulator/Headers/module.modulemap"

xcodebuild -create-xcframework \
  -library "$ARTIFACTS_DIR/ios/lib$LIB_NAME.a" \
  -headers "$ARTIFACTS_DIR/ios/Headers" \
  -library "$ARTIFACTS_DIR/ios-simulator/lib$LIB_NAME.a" \
  -headers "$ARTIFACTS_DIR/ios-simulator/Headers" \
  -output "$ARTIFACTS_DIR/$FRAMEWORK_NAME.xcframework"

echo "Built $ARTIFACTS_DIR/$FRAMEWORK_NAME.xcframework"
