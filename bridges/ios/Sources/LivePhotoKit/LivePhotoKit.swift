public struct LivePhotoKitError: Error, Equatable {
    public let message: String

    public init(_ message: String) {
        self.message = message
    }
}

public enum LivePhotoKit {
    public static let bridgeVersion = "0.1.0"

    public static func pack(_ options: PackOptions) throws -> PackResponse {
        let response = packLivephoto(options: options)
        if !response.ok {
            throw LivePhotoKitError(response.errorMessage)
        }
        return response
    }

    public static func inspect(_ options: InspectOptions) throws -> InspectResponse {
        let response = inspectLivephoto(options: options)
        if !response.ok {
            throw LivePhotoKitError(response.errorMessage)
        }
        return response
    }

    public static func unpack(_ options: UnpackOptions) throws -> UnpackResponse {
        let response = unpackLivephoto(options: options)
        if !response.ok {
            throw LivePhotoKitError(response.errorMessage)
        }
        return response
    }
}
