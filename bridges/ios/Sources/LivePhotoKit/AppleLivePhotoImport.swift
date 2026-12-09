import AVFoundation
import Foundation
import ImageIO
import Photos

extension LivePhotoKit {
    /// Pack the paired resources of an Apple Live Photo without re-encoding them.
    /// The output must be a new file in an existing, writable directory.
    public static func pack(
        livePhoto: PHLivePhoto,
        to outputURL: URL,
        allowNetworkAccess: Bool = true,
        emitCRC32C: Bool = true
    ) async throws -> PackResponse {
        guard outputURL.isFileURL else {
            throw LivePhotoKitError("Live Photo output must be a file URL")
        }

        let resources = PHAssetResource.assetResources(for: livePhoto)
        let pair = [(PHAssetResourceType.photo, PHAssetResourceType.pairedVideo),
                    (.fullSizePhoto, .fullSizePairedVideo)]
            .lazy.compactMap { photoType, videoType -> (PHAssetResource, PHAssetResource)? in
                guard let photo = resources.first(where: { $0.type == photoType }),
                      let video = resources.first(where: { $0.type == videoType }) else {
                    return nil
                }
                return (photo, video)
            }.first
        guard let (photo, video) = pair else {
            throw LivePhotoKitError("Live Photo is missing a paired photo or video resource")
        }

        let videoType: String
        if #available(iOS 26.0, *) {
            videoType = video.contentType.identifier
        } else {
            videoType = video.uniformTypeIdentifier
        }
        let (videoExtension, videoMIME) = switch videoType {
        case "com.apple.quicktime-movie": ("mov", "video/quicktime")
        case "public.mpeg-4": ("mp4", "video/mp4")
        default: throw LivePhotoKitError("Unsupported Live Photo video type: \(videoType)")
        }

        try Task.checkCancellation()
        let files = FileManager.default
        let directory = outputURL.deletingLastPathComponent()
            .appendingPathComponent(".livephoto-\(UUID().uuidString)", isDirectory: true)
        try files.createDirectory(at: directory, withIntermediateDirectories: false)
        defer { try? files.removeItem(at: directory) }

        let photoURL = directory.appendingPathComponent("photo")
        let videoURL = directory.appendingPathComponent("video.\(videoExtension)")
        try await writeResource(photo, to: photoURL, allowNetworkAccess: allowNetworkAccess)
        try Task.checkCancellation()
        try await writeResource(video, to: videoURL, allowNetworkAccess: allowNetworkAccess)
        try Task.checkCancellation()

        let stagedOutput = directory.appendingPathComponent("packed.livephoto")
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
            DispatchQueue.global(qos: .userInitiated).async {
                continuation.resume(with: Result {
                    try packResources(
                        photoURL: photoURL,
                        videoURL: videoURL,
                        videoMIME: videoMIME,
                        outputURL: stagedOutput,
                        emitCRC32C: emitCRC32C
                    )
                })
            }
        }

        try Task.checkCancellation()
        try files.moveItem(at: stagedOutput, to: outputURL)
        return PackResponse(ok: true, errorMessage: "", outputPath: outputURL.path)
    }

    private static func writeResource(
        _ resource: PHAssetResource, to url: URL, allowNetworkAccess: Bool
    ) async throws {
        let options = PHAssetResourceRequestOptions()
        options.isNetworkAccessAllowed = allowNetworkAccess
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
            PHAssetResourceManager.default().writeData(for: resource, toFile: url, options: options) { error in
                if let error {
                    continuation.resume(throwing: error)
                } else {
                    continuation.resume()
                }
            }
        }
    }

    private static func packResources(
        photoURL: URL, videoURL: URL, videoMIME: String, outputURL: URL, emitCRC32C: Bool
    ) throws {
        guard let image = CGImageSourceCreateWithURL(photoURL as CFURL, nil),
              let imageType = CGImageSourceGetType(image),
              let properties = CGImageSourceCopyPropertiesAtIndex(image, 0, nil) as? [String: Any],
              let width = properties[kCGImagePropertyPixelWidth as String] as? UInt32, width > 0,
              let height = properties[kCGImagePropertyPixelHeight as String] as? UInt32, height > 0 else {
            throw LivePhotoKitError("Could not read Live Photo image metadata")
        }
        let photoMIME: String
        switch imageType as String {
        case "public.jpeg":
            photoMIME = "image/jpeg"
        case "public.heic", "public.heif":
            photoMIME = "image/heic"
        default:
            throw LivePhotoKitError("Unsupported Live Photo image type: \(imageType)")
        }
        let orientation = properties[kCGImagePropertyOrientation as String] as? Int ?? 1
        let swapsDimensions = (5...8).contains(orientation)

        let video = AVURLAsset(url: videoURL)
        guard let duration = milliseconds(video.duration.seconds), duration > 0,
              !video.tracks(withMediaType: .video).isEmpty else {
            throw LivePhotoKitError("Live Photo video must have a video track and a positive duration")
        }
        let stillTime = stillImageTime(in: video, duration: duration)
        let makerApple = properties[kCGImagePropertyMakerAppleDictionary as String] as? [String: Any]
        let photoIdentifier = (makerApple?["17"] as? String).flatMap { $0.isEmpty ? nil : $0 }
        let videoIdentifier = video.metadata
            .first { $0.identifier == .quickTimeMetadataContentIdentifier }?.stringValue
        let creationDate = video.creationDate?.dateValue ?? Date()
        let directory = photoURL.deletingLastPathComponent()
        let manifestURL = directory.appendingPathComponent("manifest.json")
        let manifest: [String: Any] = [
            "schema": "livephoto/v1",
            "asset_id": UUID().uuidString,
            "created_at_ms": milliseconds(creationDate.timeIntervalSince1970) ?? 0,
            "duration_ms": duration,
            "width": swapsDimensions ? height : width,
            "height": swapsDimensions ? width : height,
            "cover_timestamp_ms": stillTime ?? duration / 2,
            "photo_chunk_id": 0,
            "video_chunk_id": 0,
            "photo_mime": photoMIME,
            "video_mime": videoMIME,
            "has_audio": !video.tracks(withMediaType: .audio).isEmpty,
            "playback": [
                "autoplay": false,
                "loop": false,
                "bounce": false,
                "muted_by_default": false,
                "return_to_cover": true,
                "hold_last_frame": false,
            ],
        ]
        try JSONSerialization.data(withJSONObject: manifest).write(to: manifestURL)

        var appleBridgePath: String?
        if let identifier = [videoIdentifier, photoIdentifier].compactMap({ $0 }).first(where: { !$0.isEmpty }),
           let stillTime {
            var bridge: [String: Any] = [
                "asset_identifier": identifier,
                "still_image_time_ms": stillTime,
            ]
            bridge["maker_apple_key_17"] = photoIdentifier
            bridge["quicktime_content_identifier"] = videoIdentifier
            let bridgeURL = directory.appendingPathComponent("apple.json")
            try JSONSerialization.data(withJSONObject: bridge).write(to: bridgeURL)
            appleBridgePath = bridgeURL.path
        }

        _ = try pack(PackOptions(
            manifestPath: manifestURL.path,
            photoPath: photoURL.path,
            videoPath: videoURL.path,
            outputPath: outputURL.path,
            thumbnailPath: nil,
            exifRawPath: nil,
            xmpPath: nil,
            appleBridgeJsonPath: appleBridgePath,
            androidBridgeJsonPath: nil,
            emitCrc32c: emitCRC32C
        ))
    }

    private static func stillImageTime(in video: AVURLAsset, duration: UInt64) -> UInt64? {
        for track in video.tracks(withMediaType: .metadata) {
            guard let reader = try? AVAssetReader(asset: video) else { continue }
            let output = AVAssetReaderTrackOutput(track: track, outputSettings: nil)
            guard reader.canAdd(output) else { continue }
            reader.add(output)
            let metadata = AVAssetReaderOutputMetadataAdaptor(assetReaderTrackOutput: output)
            guard reader.startReading() else { continue }
            defer { reader.cancelReading() }

            while let group = metadata.nextTimedMetadataGroup() {
                if group.items.contains(where: { $0.identifier?.rawValue == "mdta/com.apple.quicktime.still-image-time" }),
                   let time = milliseconds(group.timeRange.start.seconds), time <= duration {
                    return time
                }
            }
        }
        return nil
    }

    private static func milliseconds(_ seconds: Double) -> UInt64? {
        UInt64(exactly: (seconds * 1_000).rounded())
    }
}
