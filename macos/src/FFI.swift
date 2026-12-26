import Foundation

enum Connectivity {
    case connecting
    case connected
    case disconnected

    static func from(_ connectivity: mpclipboard_Connectivity) -> Self {
        switch connectivity {
        case MPCLIPBOARD_CONNECTIVITY_CONNECTING:
            .connecting
        case MPCLIPBOARD_CONNECTIVITY_CONNECTED:
            .connected
        case MPCLIPBOARD_CONNECTIVITY_DISCONNECTED:
            .disconnected
        default:
            fatalError("unsupported Connectivity")
        }
    }
}

private struct Output {
    let connectivity: Connectivity?
    let text: String?

    static func from(_ output: mpclipboard_Output) -> Self? {
        if output.error {
            fatalError("MPClipboard return error from .read()")
        }

        let connectivity = output.has_connectivity ? Connectivity.from(output.connectivity) : nil
        let text = output.text_len != 0 ? string(output) : nil

        if connectivity == nil && text == nil {
            return nil
        }
        return Output(connectivity: connectivity, text: text)
    }

    private static func string(_ output: mpclipboard_Output) -> String {
        let text = withUnsafeBytes(of: output.text) { bytes in
            String(validating: bytes.prefix(output.text_len), as: UTF8.self)
        }

        guard let text else {
            fatalError("non-utf8 new text in output")
        }

        return text
    }
}

enum PushResult {
    case pushed
    case dropped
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

    private func fd() -> Int32 {
        mpclipboard_get_fd(handle)
    }

    func pushText(_ text: String) -> PushResult {
        text.utf8CString.withUnsafeBufferPointer { bytes in
            let text = mpclipboard_BorrowedString(ptr: bytes.baseAddress, len: bytes.count - 1)
            let pushResult = mpclipboard_push_text(handle, text)
            switch pushResult {
            case MPCLIPBOARD_PUSH_RESULT_PUSHED:
                return .pushed
            case MPCLIPBOARD_PUSH_RESULT_DROPPED:
                return .dropped
            case MPCLIPBOARD_PUSH_RESULT_ERROR:
                fatalError("failed to push text to MPClipboard")
            default:
                fatalError("unsupported push result")
            }
        }
    }

    private func read() -> Output? {
        Output.from(mpclipboard_read(handle))
    }

    func startReading(
        onConnectivityChanged: @escaping @MainActor (Connectivity) -> Void,
        onTextReceived: @escaping @MainActor (String) -> Void
    ) -> DispatchSourceRead {
        let source = DispatchSource.makeReadSource(fileDescriptor: fd(), queue: .main)
        source.setEventHandler { [self] in
            MainActor.assumeIsolated {
                guard let output = read() else {
                    return
                }

                if let connectivity = output.connectivity {
                    onConnectivityChanged(connectivity)
                }

                if let text = output.text {
                    onTextReceived(text)
                }
            }
        }
        source.resume()
        return source
    }
}
