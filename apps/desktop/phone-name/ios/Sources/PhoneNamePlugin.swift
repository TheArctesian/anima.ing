// The name the owner gave this iPhone in Settings > General > About > Name, so the hub lists the phone by it.
// From iOS 16, `UIDevice.current.name` gives that name only to an app that holds the entitlement
// `com.apple.developer.device-information.user-assigned-device-name`; without it, iOS answers with the model ("iPhone").

import SwiftRs
import Tauri
import UIKit

struct PhoneName: Encodable {
  let name: String
}

class PhoneNamePlugin: Plugin {
  @objc public func read(_ invoke: Invoke) throws {
    DispatchQueue.main.async {
      invoke.resolve(PhoneName(name: UIDevice.current.name))
    }
  }
}

@_cdecl("init_plugin_phone_name")
public func initPlugin() -> Plugin {
  return PhoneNamePlugin()
}
