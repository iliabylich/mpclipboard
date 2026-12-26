import Cocoa

let app = NSApplication.shared

let mpclipboard = MPClipboard()
let clipboard = Clipboard()
let tray = Tray()
let notifications = Notifications()

#if !DEBUG
registerLoginItem()
#endif

notifications.requestPermission()

let mpclipboardSource = mpclipboard.startReading(
    onConnectivityChanged: { connectivity in
        tray.setConnectivity(connectivity)
    },
    onTextReceived: { text in
        clipboard.writeText(text)
        tray.pushReceived(text)
        notifications.show(text)
    }
)

let clipboardTimer = clipboard.startPolling(onCopy: { text in
    if mpclipboard.pushText(text) == .pushed {
        tray.pushSent(text)
    }
})

app.run()
