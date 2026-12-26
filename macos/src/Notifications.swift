import UserNotifications

@MainActor
final class Notifications {
    private let center: UNUserNotificationCenter = UNUserNotificationCenter.current()

    func requestPermission() {
        Task {
            do {
                if try await center.requestAuthorization(options: [.alert]) {
                    log.notice("Got permission to send notifications")
                } else {
                    log.error("Failed to get permission to send notifications")
                }
            } catch {
                log.error("Error requesting notification permission: \(error, privacy: .public)")
            }
        }
    }

    func show(_ text: String) {
        let content = UNMutableNotificationContent()
        content.title = "MPClipboard"
        content.body = text

        let request = UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)
        Task {
            do {
                try await center.add(request)
            } catch {
                log.error("Error showing notification: \(error, privacy: .public)")
            }
        }
    }
}
