import AppKit
import WebKit

@MainActor
func capture(_ webView: WKWebView, task: String) async throws {
    let output = FileManager.default.temporaryDirectory.appendingPathComponent("profiles-" + UUID().uuidString)
    try FileManager.default.createDirectory(at: output, withIntermediateDirectories: false)
    print(output.path)
    let steps = ["type", "backup", "paused"].contains(task) ? ["before", "during", "after"] : ["before", "after"]
    for phase in steps {
        let result = try await webView.callAsyncJavaScript(
            "return await Profiles.selfTest(task, phase)",
            arguments: ["task": task, "phase": phase], in: nil, contentWorld: .page)
        guard let result else { throw CocoaError(.fileReadUnknown) }
        let data = try JSONSerialization.data(withJSONObject: result, options: [.prettyPrinted, .sortedKeys])
        try data.write(to: output.appendingPathComponent(phase + ".json"))
        let image = try await webView.takeSnapshot(configuration: nil)
        guard let tiff = image.tiffRepresentation,
              let bitmap = NSBitmapImageRep(data: tiff),
              let png = bitmap.representation(using: .png, properties: [:]) else {
            throw CocoaError(.fileWriteUnknown)
        }
        try png.write(to: output.appendingPathComponent(phase + ".png"))
    }
}
