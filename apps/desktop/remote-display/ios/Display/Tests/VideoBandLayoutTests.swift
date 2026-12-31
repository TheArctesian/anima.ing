import AVFoundation
import QuartzCore
import Testing
import rootshellVNC

// Exercise the display layers before the first picture. No session, decoder or tunnel is needed.
@Suite("Remote screen bands", .serialized)
@MainActor struct VideoBandLayoutTests {
  private func videoLayer(_ renderer: VideoBandLayerRenderer) throws -> AVSampleBufferDisplayLayer {
    let layers = renderer.containerLayer.sublayers ?? []
    let displays = layers.compactMap { $0 as? AVSampleBufferDisplayLayer }
    try #require(displays.count == 1)
    return displays[0]
  }

  @Test func portraitToLandscapePreservesOneCenteredDesktop() throws {
    let renderer = VideoBandLayerRenderer()
    let video = try videoLayer(renderer)
    renderer.setScreenSize(width: 1920, height: 1080)
    renderer.setViewBounds(CGRect(x: 12, y: 18, width: 384, height: 800))
    #expect(renderer.containerLayer.frame == CGRect(x: 12, y: 310, width: 384, height: 216))
    #expect(video.frame == renderer.containerLayer.bounds)

    // With the controls now to the side, the height limits the picture instead.
    renderer.setViewBounds(CGRect(x: 24, y: 8, width: 800, height: 360))
    #expect(renderer.containerLayer.frame == CGRect(x: 104, y: 8, width: 640, height: 360))
    #expect(video.frame == renderer.containerLayer.bounds)
    let rotated = try videoLayer(renderer)
    #expect(rotated === video)
  }

  @Test func temporaryEmptyBoundsAndNewStreamDoNotCommitAPhantomFrame() throws {
    let renderer = VideoBandLayerRenderer()
    let video = try videoLayer(renderer)
    let viewport = CGRect(x: 10, y: 20, width: 360, height: 720)
    renderer.setViewBounds(viewport)
    #expect(renderer.containerLayer.frame.isEmpty)
    renderer.setScreenSize(width: 1200, height: 720)
    let previous = renderer.containerLayer.frame
    #expect(previous == CGRect(x: 10, y: 272, width: 360, height: 216))
    renderer.setViewBounds(.zero)
    renderer.beginStreamGeneration(expectedBandCount: 2)
    renderer.setScreenSize(width: 720, height: 1280)
    renderer.setBands([:])
    #expect(renderer.containerLayer.frame == previous)
    #expect(renderer.frameCommitCount == 0)
    #expect(renderer.snapshotImage() == nil)
    renderer.setViewBounds(viewport)
    #expect(renderer.containerLayer.frame == CGRect(x: 10, y: 60, width: 360, height: 640))
    #expect(video.frame == renderer.containerLayer.bounds)
  }

  @Test func retinaScaleChangesSamplingWithoutMovingThePicture() throws {
    let renderer = VideoBandLayerRenderer()
    renderer.setViewBounds(CGRect(x: 0, y: 0, width: 390, height: 844))
    renderer.setScreenSize(width: 1440, height: 900)
    let frame = renderer.containerLayer.frame
    let video = try videoLayer(renderer)
    for scale: CGFloat in [3, 2] {
      renderer.setPixelScale(scale)
      renderer.setPixelScale(0)
      renderer.setPixelScale(-1)
      #expect(renderer.containerLayer.contentsScale == scale)
      #expect(video.contentsScale == scale)
      #expect(renderer.containerLayer.frame == frame)
      #expect(video.frame == renderer.containerLayer.bounds)
    }
  }
}
