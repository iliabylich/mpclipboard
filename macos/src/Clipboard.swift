import Cocoa

@MainActor
final class Clipboard {
    private let pasteboard = NSPasteboard.general
    private var lastChangeCount: Int

    init() {
        lastChangeCount = pasteboard.changeCount
    }

    private func pollOnce() -> String? {
        let changeCount = pasteboard.changeCount
        guard changeCount != lastChangeCount else {
            return nil
        }
        lastChangeCount = changeCount
        return pasteboard.string(forType: .string)
    }

    func startPolling(onCopy: @escaping @MainActor (String) -> Void) -> Timer {
        let timer = Timer(timeInterval: 1.0, repeats: true) { [self] _ in
            MainActor.assumeIsolated {
                if let copiedText = pollOnce() {
                    onCopy(copiedText)
                }
            }
        }
        RunLoop.main.add(timer, forMode: .common)
        return timer
    }

    func writeText(_ text: String) {
        pasteboard.clearContents()
        pasteboard.setString(text, forType: .string)
    }
}
