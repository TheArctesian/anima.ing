import CoreLocation
import Network
import Tauri
import UIKit

private struct Request: Decodable { let action: String }
private struct Observation: Encodable {
  let time: Int64
  let latitude, longitude, accuracy: Double
}

final class Positions: NSObject, CLLocationManagerDelegate {
  private let beacons = MapBeacons()
  private let manager = CLLocationManager()
  private var pending: Invoke?
  private var reader: Invoke?
  private var latest: Observation?
  private var changed = false
  private var reduced = false
  private var withdrawPrecise = false

  private var authorization: CLAuthorizationStatus {
    if #available(iOS 14, *) { return manager.authorizationStatus }
    return CLLocationManager.authorizationStatus()
  }

  func command(_ invoke: Invoke, monitor: NWPathMonitor) {
    switch (try? invoke.parseArgs(Request.self))?.action {
    case "discover": beacons.browse(invoke, monitor: monitor)
    case "start":
      pending = invoke
      manager.delegate = self
      if authorization == .notDetermined {
        manager.requestWhenInUseAuthorization()
      } else {
        authorize(authorization)
      }
    case "read":
      guard manager.delegate != nil else { return invoke.reject("Location disabled.") }
      reader?.reject("Location read replaced.")
      reader = invoke
      if changed || (withdrawPrecise && UIApplication.shared.isProtectedDataAvailable) { return deliver() }
      // Core Location can wake a suspended app for only a short time. Complete the
      // pending read directly from the callback, even when JS timers are paused.
      DispatchQueue.main.asyncAfter(deadline: .now() + 60) { [weak self, weak invoke] in
        guard let self = self, let invoke = invoke, self.reader === invoke else { return }
        if let time = self.latest?.time,
           Date().timeIntervalSince1970 - Double(time) / 1000 >= 150 {
          self.manager.stopUpdatingLocation()
          self.manager.startUpdatingLocation()
        }
        self.deliver()
      }
    case "stop":
      stop()
      invoke.resolve([String: String]())
    default: invoke.reject("Invalid location action.")
    }
  }

  @objc private func deliver() {
    guard let request = reader else { return }
    reader = nil
    if !UIApplication.shared.isProtectedDataAvailable {
      changed = false
      return request.resolve(["locked": true])
    }
    if withdrawPrecise {
      withdrawPrecise = false
      return request.resolve(["withdraw": true])
    }
    changed = false
    if let sample = latest { request.resolve(sample) } else { request.resolve([String: String]()) }
  }

  private func stop() {
    beacons.cancel()
    manager.stopUpdatingLocation()
    manager.stopMonitoringSignificantLocationChanges()
    manager.delegate = nil
    NotificationCenter.default.removeObserver(self)
    pending?.reject("Location unavailable.")
    reader?.reject("Location disabled.")
    pending = nil
    reader = nil
    latest = nil
    withdrawPrecise = false
    changed = false
  }

  @objc private func tune() {
    let background = UIApplication.shared.applicationState == .background
    let economical = background || ProcessInfo.processInfo.isLowPowerModeEnabled
    manager.desiredAccuracy = reduced ? kCLLocationAccuracyKilometer :
      (economical ? kCLLocationAccuracyHundredMeters : kCLLocationAccuracyNearestTenMeters)
    manager.distanceFilter = reduced ? 500 : (economical ? 100 : 25)
  }

  private func authorize(_ status: CLAuthorizationStatus) {
    guard manager.delegate != nil else { return }
    if status == .notDetermined && pending != nil { return }
    guard status == .authorizedAlways || status == .authorizedWhenInUse else { return stop() }
    if #available(iOS 14, *) {
      let approximate = manager.accuracyAuthorization == .reducedAccuracy
      if approximate && !reduced && pending == nil {
        latest = nil
        withdrawPrecise = true
        deliver()
      }
      reduced = approximate
    }
    tune()
    if status == .authorizedAlways && CLLocationManager.significantLocationChangeMonitoringAvailable() {
      manager.startMonitoringSignificantLocationChanges()
    } else {
      manager.stopMonitoringSignificantLocationChanges()
    }
    guard let request = pending else { return }
    pending = nil
    NotificationCenter.default.addObserver(self, selector: #selector(deliver),
      name: UIApplication.protectedDataDidBecomeAvailableNotification, object: nil)
    for name in [UIApplication.didEnterBackgroundNotification, UIApplication.didBecomeActiveNotification,
                 Notification.Name.NSProcessInfoPowerStateDidChange] {
      NotificationCenter.default.addObserver(self, selector: #selector(tune), name: name, object: nil)
    }
    manager.pausesLocationUpdatesAutomatically = false
    manager.showsBackgroundLocationIndicator = true
    manager.allowsBackgroundLocationUpdates = true
    manager.startUpdatingLocation()
    request.resolve([String: String]())
  }

  @available(iOS 14, *)
  func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
    authorize(manager.authorizationStatus)
  }

  func locationManager(_ manager: CLLocationManager, didChangeAuthorization status: CLAuthorizationStatus) {
    authorize(status)
  }

  func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
    guard manager.delegate != nil, let fix = locations.last, fix.horizontalAccuracy >= 0,
          CLLocationCoordinate2DIsValid(fix.coordinate) else { return }
    let time = Int64(fix.timestamp.timeIntervalSince1970 * 1000)
    guard time > (latest?.time ?? 0) else { return }
    latest = Observation(time: time, latitude: fix.coordinate.latitude, longitude: fix.coordinate.longitude,
                         accuracy: fix.horizontalAccuracy)
    changed = true
    deliver()
  }

  func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) {
    if (error as? CLError)?.code == .denied { stop() }
  }
}
