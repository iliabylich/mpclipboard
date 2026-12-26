import Cocoa
import ServiceManagement

let app = NSApplication.shared

let mpclipboard: MPClipboard = MPClipboard()
let clipboard: Clipboard = Clipboard()
let tray: Tray = Tray()
let notifications: Notifications = Notifications()

func registerLoginItem() {
    let service = SMAppService.mainApp
    guard service.status == .notRegistered else {
        return
    }
    do {
        try service.register()
    } catch {
        log.error("Error registering login item: \(error, privacy: .public)")
    }
}

@MainActor
func readMPClipboard() {
    guard let output = mpclipboard.read() else {
        return
    }

    if let connectivity = output.connectivity {
        tray.setConnectivity(connectivity)
    }

    if let text = output.text {
        clipboard.writeText(text)
        tray.pushReceived(text)
        notifications.show(text)
    }
}

ProcessInfo.processInfo.disableAutomaticTermination("MPClipboard runs continuously as a menu bar clipboard sync agent")
ProcessInfo.processInfo.disableSuddenTermination()

#if !DEBUG
registerLoginItem()
#endif

notifications.requestPermission()

let mpclipboardSource = DispatchSource.makeReadSource(fileDescriptor: mpclipboard.fd(), queue: .main)
mpclipboardSource.setEventHandler {
    MainActor.assumeIsolated {
        readMPClipboard()
    }
}
mpclipboardSource.resume()

let clipboardTimer = clipboard.startPolling(onCopy: { text in
    if mpclipboard.pushText(text) == .pushed {
        tray.pushSent(text)
    }
})

app.run()
