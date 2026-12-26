import ServiceManagement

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
