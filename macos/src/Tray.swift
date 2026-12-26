import Cocoa

@MainActor
final class Tray {
    private let redImage = NSImage(resource: .red)
    private let greenImage = NSImage(resource: .green)
    private let yellowImage = NSImage(resource: .yellow)

    private let statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
    private let menu = NSMenu()

    private static let maxItemsCount = 5 // 4 clips + Quit

    init() {
        statusItem.button?.image = redImage

        menu.addItem(withTitle: "Quit", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        statusItem.menu = menu
    }

    func setConnectivity(_ connectivity: Connectivity) {
        statusItem.button?.image =
            switch connectivity {
            case .connected: greenImage
            case .connecting: yellowImage
            case .disconnected: redImage
            }
    }

    func pushSent(_ text: String) {
        push("S \(text)")
    }

    func pushReceived(_ text: String) {
        push("R \(text)")
    }

    private func push(_ text: String) {
        while menu.items.count >= Tray.maxItemsCount {
            menu.items.remove(at: menu.items.count - 2)
        }

        menu.insertItem(withTitle: text, action: nil, keyEquivalent: "", at: 0)
    }
}
