import CoreLocation
import Foundation

/// Location access, asked for only when the first location reminder is
/// set (or "Use my location" is pressed). "While using the app" is enough
/// on iOS: iOS itself watches the places and delivers the reminder, even
/// with Dolisty closed.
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

    static func allowed(_ status: CLAuthorizationStatus) -> Bool {
        #if os(iOS)
        return status == .authorizedWhenInUse || status == .authorizedAlways
        #else
        return status == .authorizedAlways || status == .authorized
        #endif
    }

    static var canWatch: Bool { allowed(shared.manager.authorizationStatus) }

    var denied: Bool {
        manager.authorizationStatus == .denied || manager.authorizationStatus == .restricted
    }

    /// Asks the first time; afterwards reports what the user chose.
    func request(_ done: @escaping (Bool) -> Void) {
        let status = manager.authorizationStatus
        if status == .notDetermined {
            waitingForAccess.append(done)
            #if os(iOS)
            manager.requestWhenInUseAuthorization()
            #else
            manager.requestAlwaysAuthorization()
            #endif
        } else {
            done(LocationAccess.allowed(status))
        }
    }

    /// Where the device is now.
    func current(_ done: @escaping (CLLocation?) -> Void) {
        request { ok in
            guard ok else { return done(nil) }
            self.waitingForFix.append(done)
            self.manager.requestLocation()
        }
    }

    func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        guard manager.authorizationStatus != .notDetermined else { return }
        let ok = LocationAccess.allowed(manager.authorizationStatus)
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
