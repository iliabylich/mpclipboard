import Foundation

enum Connectivity {
    case connecting
    case connected
    case disconnected

    init?(_ output: mpclipboard_Output) {
        guard output.has_connectivity else {
            return nil
        }

        self = switch output.connectivity {
        case .MPCLIPBOARD_CONNECTIVITY_CONNECTING: .connecting
        case .MPCLIPBOARD_CONNECTIVITY_CONNECTED: .connected
        case .MPCLIPBOARD_CONNECTIVITY_DISCONNECTED: .disconnected
        }
    }
}

enum PushResult {
    case pushed
    case dropped

    init(_ pushResult: mpclipboard_PushResult) {
        self = switch pushResult {
        case .MPCLIPBOARD_PUSH_RESULT_PUSHED: .pushed
        case .MPCLIPBOARD_PUSH_RESULT_DROPPED: .dropped
        case .MPCLIPBOARD_PUSH_RESULT_ERROR: fatalError("failed to push text to MPClipboard")
        }
    }
}

@MainActor
final class MPClipboard {
    private let handle: OpaquePointer

    init() {
        guard let handle = mpclipboard_new_from_file() else {
            fatalError("NULL mpclipboard")
        }

        self.handle = handle
    }

    isolated deinit {
        mpclipboard_drop(handle)
    }

    func pushText(_ text: String) -> PushResult {
        text.utf8CString.withUnsafeBufferPointer { bytes in
            let text = mpclipboard_BorrowedString(ptr: bytes.baseAddress, len: bytes.count - 1)
            return PushResult(mpclipboard_push_text(handle, text))
        }
    }

    func startReading(
        onConnectivityChanged: @escaping @MainActor (Connectivity) -> Void,
        onTextReceived: @escaping @MainActor (String) -> Void
    ) -> DispatchSourceRead {
        let source = DispatchSource.makeReadSource(fileDescriptor: mpclipboard_get_fd(handle), queue: .main)
        source.setEventHandler { [self] in
            MainActor.assumeIsolated {
                let output = mpclipboard_read(handle)
                if output.error {
                    fatalError("failed to read from MPClipboard")
                }

                if let connectivity = Connectivity(output) {
                    onConnectivityChanged(connectivity)
                }

                if let text = textFrom(output) {
                    onTextReceived(text)
                }
            }
        }
        source.resume()
        return source
    }
}

private func textFrom(_ output: mpclipboard_Output) -> String? {
    guard output.text_len != 0 else {
        return nil
    }

    let text = withUnsafeBytes(of: output.text) { bytes in
        String(validating: bytes.prefix(output.text_len), as: UTF8.self)
    }

    guard let text else {
        fatalError("non-utf8 new text in output")
    }

    return text
}
