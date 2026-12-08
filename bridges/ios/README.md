# LivePhotoKit iOS Bridge

`LivePhotoKit` exposes the Rust toolkit's `.livephoto` pack, inspect, and unpack operations to Swift through UniFFI. It targets iOS devices and simulators. Importing or restoring native Apple Live Photos is not implemented.

## Build

Run from the repository root on a Mac with Xcode and Rust installed via rustup:

```sh
./bridges/ios/build-xcframework.sh
```

The script builds the Rust FFI library, generates Swift bindings, and writes:

- `bridges/ios/Artifacts/livephotoFFI.xcframework`
- `bridges/ios/Sources/LivePhotoKit/livephoto.swift`

The generated bindings and XCFramework are local build outputs. Build them before adding `bridges/ios` as a local Swift package in Xcode.
