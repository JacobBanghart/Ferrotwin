// ferrotwin-location on iOS: one CLLocationManager, made and used on the main thread (its delegate
// calls come on the thread that made it). Everything comes from one stream of updates
// (startUpdatingLocation), never requestLocation, which Core Location can't run alongside it: the
// updates run while a one-shot fix is waiting, or while a watch runs and the app is in front.
// Each watch's distance is filtered here, so watches don't change each other's updates.

import CoreLocation
import UIKit

final class TwinLocation: NSObject, LocationPlatform, CLLocationManagerDelegate, @unchecked Sendable {
    private static let shared = TwinLocation()

    private var manager: CLLocationManager!
    /// What permission() and servicesEnabled() answer from any thread, read on the main thread
    /// (the permission) and off it (whether location is on: Core Location warns when that's
    /// read on the main thread).
    private let lock = NSLock()
    private var cached: LocationPermission = .notAsked
    private var servicesOn = true
    /// Asked and waiting for the user's choice.
    private var prompting = false
    /// One-shot requests waiting for a fix: the oldest fix each takes, when each gives up, and
    /// (precise) the best fix too coarse to answer at once, which answers at the deadline.
    private var pending: [UInt64: (request: LocationRequest, since: Date, deadline: DispatchWorkItem, best: CLLocation?)] = [:]
    /// A precise one-shot answers at once with a fix this good; the updates' first is often a
    /// coarse one (Wi-Fi, cell).
    private static let preciseEnough: CLLocationAccuracy = 100
    /// The watches, and the fix each last had (its distance is measured from it).
    private var watches: [UInt64: (request: LocationWatch, last: CLLocation?)] = [:]
    private var inFront = true
    private var updating = false

    static func install() {
        let shared = shared
        let setUp = {
            shared.manager = CLLocationManager()
            shared.manager.delegate = shared
            shared.manager.distanceFilter = kCLDistanceFilterNone
            shared.refresh()
            shared.readServices {}
            let center = NotificationCenter.default
            _ = center.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: .main) { _ in
                shared.inFront = false
                shared.updateRunning()
            }
            _ = center.addObserver(forName: UIApplication.willEnterForegroundNotification, object: nil, queue: .main) { _ in
                shared.inFront = true
                // Each watch starts again with a fix, as on Android, moved or not.
                for id in shared.watches.keys { shared.watches[id]?.last = nil }
                shared.updateRunning()
            }
        }
        if Thread.isMainThread { setUp() } else { DispatchQueue.main.sync(execute: setUp) }
        installLocationPlatform(platform: shared)
    }

    /// Reads the permission again (main thread).
    private func refresh() {
        let precise = manager.accuracyAuthorization == .fullAccuracy
        let now: LocationPermission
        switch manager.authorizationStatus {
        case .notDetermined: now = .notAsked
        // Also while location is off for the whole phone: servicesEnabled() tells them apart.
        case .denied, .restricted: now = .denied
        case .authorizedAlways: now = .always(precise: precise)
        case .authorizedWhenInUse: now = .whileUsing(precise: precise)
        @unknown default: now = .denied
        }
        lock.lock()
        cached = now
        lock.unlock()
    }

    /// Reads whether location is on off the main thread, then runs `then` on it.
    private func readServices(then: @escaping @Sendable () -> Void) {
        DispatchQueue.global(qos: .userInitiated).async {
            let on = CLLocationManager.locationServicesEnabled()
            self.lock.lock()
            self.servicesOn = on
            self.lock.unlock()
            DispatchQueue.main.async(execute: then)
        }
    }

    func permission() -> LocationPermission {
        lock.lock()
        defer { lock.unlock() }
        return cached
    }

    func servicesEnabled() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return servicesOn
    }

    func requestPermission(precise _: Bool) {
        DispatchQueue.main.async {
            guard self.manager.authorizationStatus == .notDetermined else {
                return locationPermissionAnswered(permission: self.permission())
            }
            self.prompting = true
            self.manager.requestWhenInUseAuthorization()
        }
    }

    func openSettings() -> Bool {
        guard let url = URL(string: UIApplication.openSettingsURLString) else { return false }
        DispatchQueue.main.async { UIApplication.shared.open(url) }
        return true
    }

    func current(id: UInt64, request: LocationRequest) {
        DispatchQueue.main.async {
            if !self.servicesEnabled() { return locationFailed(id: id, error: .servicesOff) }
            let since = Date(timeIntervalSinceNow: -Double(request.maxAgeMs) / 1000)
            if let last = self.manager.location, last.horizontalAccuracy >= 0, last.timestamp >= since {
                return locationFixed(id: id, fix: Self.fix(last))
            }
            let deadline = DispatchWorkItem {
                guard let waiting = self.pending.removeValue(forKey: id) else { return }
                if let best = waiting.best {
                    locationFixed(id: id, fix: Self.fix(best))
                } else {
                    locationFailed(id: id, error: .timeout)
                }
                self.updateRunning()
            }
            self.pending[id] = (request, since, deadline, nil)
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(Int(request.timeoutMs)), execute: deadline)
            self.updateRunning()
        }
    }

    func startUpdates(id: UInt64, request: LocationWatch) {
        DispatchQueue.main.async {
            if !self.servicesEnabled() { return locationFailed(id: id, error: .servicesOff) }
            self.watches[id] = (request, nil)
            self.updateRunning()
        }
    }

    func stopUpdates(id: UInt64) {
        DispatchQueue.main.async {
            self.watches.removeValue(forKey: id)
            self.updateRunning()
        }
    }

    /// Updates run while a one-shot fix waits, or a watch runs with the app in front, at the best
    /// accuracy any of them wants.
    private func updateRunning() {
        let watching = inFront ? watches.values.map(\.request.accuracy) : []
        let wanted = pending.values.map(\.request.accuracy) + watching
        guard !wanted.isEmpty else {
            if updating { manager.stopUpdatingLocation() }
            updating = false
            return
        }
        manager.desiredAccuracy = wanted.contains(.precise) ? kCLLocationAccuracyBest : kCLLocationAccuracyReduced
        if !updating { manager.startUpdatingLocation() }
        updating = true
    }

    private func failAll(_ error: LocationError) {
        for (id, waiting) in pending {
            waiting.deadline.cancel()
            locationFailed(id: id, error: error)
        }
        pending.removeAll()
        for id in watches.keys { locationFailed(id: id, error: error) }
        updateRunning()
    }

    private static func fix(_ location: CLLocation) -> LocationFix {
        LocationFix(
            latitude: location.coordinate.latitude,
            longitude: location.coordinate.longitude,
            accuracyM: location.horizontalAccuracy,
            altitudeM: location.verticalAccuracy >= 0 ? location.altitude : nil,
            speedMps: location.speed >= 0 ? location.speed : nil,
            headingDeg: location.course >= 0 ? location.course : nil,
            atMs: Int64(location.timestamp.timeIntervalSince1970 * 1000)
        )
    }

    // MARK: CLLocationManagerDelegate (main thread)

    func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        refresh()
        // The first call comes when the manager is made, before anything was asked.
        if prompting, manager.authorizationStatus != .notDetermined {
            prompting = false
            locationPermissionAnswered(permission: permission())
        }
        // Location turned off for the phone comes here too, as denied.
        readServices {
            if !self.permission().allowed() {
                self.failAll(self.servicesEnabled() ? .denied : .servicesOff)
            }
        }
    }

    func locationManager(_: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
        guard let last = locations.last, last.horizontalAccuracy >= 0 else { return }
        let fix = Self.fix(last)
        // A one-shot takes a fix no older than its max age: the first update can be a cached one.
        for (id, waiting) in pending where last.timestamp >= waiting.since {
            if waiting.request.accuracy == .precise, last.horizontalAccuracy > Self.preciseEnough {
                if waiting.best.map({ last.horizontalAccuracy < $0.horizontalAccuracy }) ?? true {
                    pending[id]?.best = last
                }
                continue
            }
            waiting.deadline.cancel()
            pending.removeValue(forKey: id)
            locationFixed(id: id, fix: fix)
        }
        if inFront {
            for (id, watch) in watches {
                if let before = watch.last, last.distance(from: before) < watch.request.minDistanceM { continue }
                watches[id]?.last = last
                locationFixed(id: id, fix: fix)
            }
        }
        updateRunning()
    }

    func locationManager(_: CLLocationManager, didFailWithError error: Error) {
        // locationUnknown is transient: the updates keep trying, until each request's own timeout.
        guard let error = error as? CLError, error.code != .locationUnknown else { return }
        failAll(error.code == .denied ? .denied : .failed(message: error.localizedDescription))
    }
}

private extension LocationPermission {
    func allowed() -> Bool {
        switch self {
        case .whileUsing, .always: true
        default: false
        }
    }
}
