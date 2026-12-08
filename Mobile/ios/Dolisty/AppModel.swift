import Foundation
import Observation
import SwiftUI

enum Route: Hashable {
    case list(String)
    case task(String)
    case settings
}

/// What the screens share. The data lives in the Rust core; `rev` goes up
/// after every change and the screens read the core again when it does.
@Observable
@MainActor
final class AppModel {
    static let shared = AppModel()

    let core: Dolisty
    var rev = 0
    var path: [Route] = [.list("today")]
    var message: String?
    @ObservationIgnored private var timer: Timer?

    private init() {
        let dir = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Dolisty", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        // iOS lets apps broadcast only with an entitlement Apple grants on
        // request, so the iPhone reaches computers by their address.
        core = Dolisty.open(dir: dir.path, deviceName: UIDevice.current.name, discovery: false)
        message = core.takeNote()
    }

    /// Call after changing the data.
    func changed() {
        rev += 1
        Reminders.schedule(core)
    }

    func toast(_ text: String) {
        message = text
    }

    func open(task id: String) {
        path.removeAll { if case .task = $0 { return true } else { return false } }
        path.append(.task(id))
    }

    /// On screen, sync runs and is polled; off screen, it stops.
    func setActive(_ active: Bool) {
        timer?.invalidate()
        timer = nil
        let core = core
        DispatchQueue.global(qos: .utility).async { core.setActive(active: active) }
        if active {
            timer = Timer.scheduledTimer(withTimeInterval: 1.5, repeats: true) { [weak self] _ in
                DispatchQueue.global(qos: .utility).async {
                    let changed = core.tick()
                    if changed {
                        DispatchQueue.main.async { self?.changed() }
                    }
                }
            }
        } else {
            Reminders.schedule(core)
        }
    }
}
