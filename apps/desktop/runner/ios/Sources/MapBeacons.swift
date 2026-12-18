import Network
import Tauri
import UIKit

// All callbacks run on the main queue. Bonjour browsing requests no TXT or address resolution.
final class MapBeacons: NSObject {
  private var browser: NWBrowser?
  private var pending: Invoke?

  private func wifi(_ path: NWPath) -> NWInterface? {
    guard UIApplication.shared.applicationState == .active,
          path.status == .satisfied, path.usesInterfaceType(.wifi),
          !path.usesInterfaceType(.other), !path.usesInterfaceType(.cellular),
          !path.usesInterfaceType(.wiredEthernet) else { return nil }
    let radios = path.availableInterfaces.filter { $0.type == .wifi }
    guard radios.count == 1, radios[0].name == "en0" else { return nil }
    return radios[0]
  }

  func browse(_ invoke: Invoke, monitor: NWPathMonitor) {
    guard browser == nil, let radio = wifi(monitor.currentPath) else {
      return invoke.resolve(["names": [String]()])
    }
    let parameters = NWParameters()
    parameters.requiredInterface = radio
    parameters.includePeerToPeer = false
    let scan = NWBrowser(for: .bonjour(type: "_anima-map._udp", domain: "local."), using: parameters)
    browser = scan
    pending = invoke
    NotificationCenter.default.addObserver(self, selector: #selector(cancel),
      name: UIApplication.willResignActiveNotification, object: nil)
    scan.stateUpdateHandler = { [weak self, weak scan] state in
      guard let self = self, let scan = scan, self.browser === scan else { return }
      switch state {
      case .failed, .waiting, .cancelled: self.cancel()
      default: break
      }
    }
    scan.start(queue: .main)
    DispatchQueue.main.asyncAfter(deadline: .now() + 7) { [weak self, weak scan] in
      guard let self = self, let scan = scan, self.browser === scan else { return }
      guard self.wifi(monitor.currentPath) == radio, case .ready = scan.state else {
        return self.cancel()
      }
      var names = Set<String>()
      for result in scan.browseResults {
        guard result.interfaces == [radio],
              case let .service(name, _, _, _) = result.endpoint,
              (1...63).contains(name.utf8.count) else { continue }
        names.insert(name)
        if names.count > 32 { return self.cancel() }
      }
      self.finish(Array(names))
    }
  }

  @objc func cancel() { finish([]) }

  private func finish(_ names: [String]) {
    NotificationCenter.default.removeObserver(self)
    browser?.cancel()
    browser = nil
    let request = pending
    pending = nil
    request?.resolve(["names": names])
  }
}
