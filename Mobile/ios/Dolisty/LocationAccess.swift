import CoreLocation
import Foundation

/// Location access, asked for only when the first location reminder is
/// set. "While using the app" is enough: iOS itself watches the places and
/// delivers the reminder, even with Dolisty closed.
final class LocationAccess: NSObject, CLLocationManagerDelegate {
    static let shared = LocationAccess()
    private let manager = CLLocationManager()
    private var waitingForAccess: [(Bool) -> Void] = []
    private var waitingForFix: [(CLLocation?) -> Void] = []

    override private init() {
        super.init()
        manager.delegate = self
        manager.desiredAccuracy = kCLLocationAccuracyHundredMeters
    }

    static var canWatch: Bool {
        switch CLLocationManager().authorizationStatus {
        case .authorizedWhenInUse, .authorizedAlways: return true
        default: return false
        }
    }

    var status: CLAuthorizationStatus { manager.authorizationStatus }

    /// Asks the first time; afterwards reports what the user chose.
    func request(_ done: @escaping (Bool) -> Void) {
        switch manager.authorizationStatus {
        case .notDetermined:
            waitingForAccess.append(done)
            manager.requestWhenInUseAuthorization()
        case .authorizedWhenInUse, .authorizedAlways:
            done(true)
        default:
            done(false)
        }
    }

    /// Where the phone is now.
    func current(_ done: @escaping (CLLocation?) -> Void) {
        request { ok in
            guard ok else { return done(nil) }
            self.waitingForFix.append(done)
            self.manager.requestLocation()
        }
    }

    func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        guard manager.authorizationStatus != .notDetermined else { return }
        let ok = LocationAccess.canWatch
        let waiting = waitingForAccess
        waitingForAccess = []
        waiting.forEach { $0(ok) }
    }

    func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
        let waiting = waitingForFix
        waitingForFix = []
        waiting.forEach { $0(locations.last) }
    }

    func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) {
        let waiting = waitingForFix
        waitingForFix = []
        waiting.forEach { $0(nil) }
    }
}
