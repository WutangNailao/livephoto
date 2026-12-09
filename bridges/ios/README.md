# LivePhotoKit iOS Bridge

`LivePhotoKit` exposes the Rust toolkit's `.livephoto` pack, inspect, and unpack operations to Swift through UniFFI. It targets iOS devices and simulators.

## Build

Run from the repository root on a Mac with Xcode and Rust installed via rustup:

```sh
./bridges/ios/build-xcframework.sh
```

The script builds the Rust FFI library, generates Swift bindings, and writes:

- `bridges/ios/Artifacts/livephotoFFI.xcframework`
- `bridges/ios/Sources/LivePhotoKit/livephoto.swift`

The generated bindings and XCFramework are local build outputs. Build them before adding `bridges/ios` as a local Swift package in Xcode.

## Import an Apple Live Photo

Pass a full `PHLivePhoto` from PhotoKit and a new file URL in a writable directory:

```swift
import LivePhotoKit
import Photos

func packLivePhoto(_ photo: PHLivePhoto, to outputURL: URL) async throws {
    _ = try await LivePhotoKit.pack(livePhoto: photo, to: outputURL)
}
```

The bridge packs the original JPEG or HEIC and paired MOV or MP4 without re-encoding, and generates the manifest. It uses the video's still-image timestamp when available, or the midpoint otherwise. Apple bridge metadata is written when both a pairing identifier and the still-image timestamp are available. PhotoKit may download resources from iCloud; pass `allowNetworkAccess: false` to require local resources.

Restoring a `.livephoto` file to the Apple photo library is not implemented.
