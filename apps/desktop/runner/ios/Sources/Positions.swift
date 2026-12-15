import CoreLocation
import Tauri

private struct Request: Decodable { let action: String }
private struct Observation: Encodable {
  let time: Int64
  let latitude, longitude, accuracy: Double
}

final class Positions: NSObject, CLLocationManagerDelegate {
  private let manager = CLLocationManager()
  private var pending: Invoke?
  private var latest: Observation?

  func command(_ invoke: Invoke) {
    switch (try? invoke.parseArgs(Request.self))?.action {
    case "start":
      pending = invoke
      manager.delegate = self
      if CLLocationManager.authorizationStatus() == .notDetermined {
        manager.requestWhenInUseAuthorization()
      } else {
        authorize(CLLocationManager.authorizationStatus())
      }
    case "read":
      guard manager.delegate != nil else { return invoke.reject("Location disabled.") }
      if let sample = latest { invoke.resolve(sample) } else { invoke.resolve([String: String]()) }
    case "stop":
      stop()
      invoke.resolve([String: String]())
    default: invoke.reject("Invalid location action.")
    }
  }

  private func stop() {
    manager.stopUpdatingLocation()
    manager.delegate = nil
    pending?.reject("Location unavailable.")
    pending = nil
    latest = nil
  }

  private func authorize(_ status: CLAuthorizationStatus) {
    if status == .notDetermined { return }
    guard status == .authorizedAlways || status == .authorizedWhenInUse else { return stop() }
    guard let request = pending else { return }
    pending = nil
    manager.desiredAccuracy = kCLLocationAccuracyNearestTenMeters
    manager.pausesLocationUpdatesAutomatically = false
    manager.showsBackgroundLocationIndicator = true
    manager.allowsBackgroundLocationUpdates = true
    manager.startUpdatingLocation()
    request.resolve([String: String]())
  }

  func locationManager(_ manager: CLLocationManager, didChangeAuthorization status: CLAuthorizationStatus) {
    authorize(status)
  }

  func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
    guard let fix = locations.last, fix.horizontalAccuracy >= 0 else { return }
    latest = Observation(time: Int64(fix.timestamp.timeIntervalSince1970 * 1000),
                         latitude: fix.coordinate.latitude, longitude: fix.coordinate.longitude,
                         accuracy: fix.horizontalAccuracy)
  }

  func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) {
    if (error as? CLError)?.code == .denied { stop() }
  }
}
