import Foundation
import ImageIO
import Testing
@testable import RFBTransport

@Suite("Remote clipboard conversion")
struct ClipboardConversionTests {
    @Test func honorsWindowsByteOffsetsWithoutMarkers() {
        // Windows separates fields with CRLF. The body has multibyte text on both sides.
        let prefix = "<html><body><p>前</p><strong>"
        let selected = "café 🐚"
        let suffix = "</strong><p>後</p></body></html>"
        let format = "Version:1.0\r\nStartFragment:%010d\r\nEndFragment:%010d\r\n"
        let start = String(format: format, 0, 0).utf8.count + prefix.utf8.count
        let header = String(format: format, start, start + selected.utf8.count)
        let payload = Data((header + prefix + selected + suffix).utf8)
        let html = String(decoding: ClipboardHTMLFragment.unwrap(payload), as: UTF8.self)
        #expect(html.contains("<strong>café 🐚</strong>"))
        #expect(!html.contains("前"))
        #expect(!html.contains("後"))
    }

    @Test func textMayPrecedeTheFirstTag() {
        let format = "Version:1.0\r\nStartFragment:%010d\r\nEndFragment:%010d\r\n"
        let start = String(format: format, 0, 0).utf8.count
        let header = String(format: format, start, start + 4)
        let payload = Data((header + "keep<i>omit</i>").utf8)
        let html = String(decoding: ClipboardHTMLFragment.unwrap(payload), as: UTF8.self)
        #expect(html.contains("keep"))
        #expect(!html.contains("omit"))
        #expect(!html.contains("Version:"))
    }

    @Test func embeddedCommentsCannotShortenTheSelection() {
        let fragment = "<b>前</b><!--EndFragment--><i>café</i>"
        let html = "<html><head><!--StartFragment--></head><body>\(fragment)</body></html>"
        let encoded = ClipboardHTMLFragment.wrap(Data(html.utf8))
        let decoded = String(decoding: ClipboardHTMLFragment.unwrap(encoded), as: UTF8.self)
        #expect(decoded.contains("<body>\(fragment)</body>"))
    }

    @Test func quotedBodyAttributeStaysOutsideTheSelection() {
        let document = #"<html><body title="x > y"><em>selection</em></body></html>"#
        let encoded = ClipboardHTMLFragment.wrap(Data(document.utf8))
        let html = String(decoding: ClipboardHTMLFragment.unwrap(encoded), as: UTF8.self)
        #expect(html.contains(#"<body title="x > y"><em>selection</em></body>"#))
    }

    @Test func malformedOffsetsFallBackToTheMarkedSelection() {
        let header = "Version:0.9\nStartFragment:-1\nEndFragment:999999\n"
        let body = "<p>omit</p><!--StartFragment--><em>keep</em><!--EndFragment--><p>omit</p>"
        let html = String(decoding: ClipboardHTMLFragment.unwrap(Data((header + body).utf8)), as: UTF8.self)
        #expect(html.contains("<em>keep</em>"))
        #expect(!html.contains("omit"))
        let inHeader = "Version:1.0\r\nStartFragment:0\r\nEndFragment:7\r\n"
        let recovered = ClipboardHTMLFragment.unwrap(Data((inHeader + body).utf8))
        #expect(String(decoding: recovered, as: UTF8.self) == html)
        let plain = Data("<em>no header</em>".utf8)
        #expect(ClipboardHTMLFragment.unwrap(plain) == plain)
    }

    @Test func bitmapRoundTripRespectsDecodedBudget() throws {
        // Generate a two-pixel sample in memory. No clipboard or file access.
        let color = CGColorSpaceCreateDeviceRGB()
        let bitmap = try #require(CGContext(data: nil, width: 2, height: 1, bitsPerComponent: 8,
                                            bytesPerRow: 8, space: color,
                                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
        let image = try #require(bitmap.makeImage())
        let png = NSMutableData()
        let writer = try #require(CGImageDestinationCreateWithData(png, "public.png" as CFString, 1, nil))
        CGImageDestinationAddImage(writer, image, nil)
        #expect(CGImageDestinationFinalize(writer))
        let dib = try #require(ClipboardDIB.dib(fromImage: png as Data))
        let bmp = try #require(ClipboardDIB.bmpFile(fromDIB: dib))
        let decoded = try #require(ClipboardImageBudget.image(from: bmp, maximumBytes: 8))
        #expect(decoded.width == 2)
        #expect(decoded.height == 1)
        #expect(ClipboardImageBudget.image(from: bmp, maximumBytes: 7) == nil)
        #expect(ClipboardDIB.bmpFile(fromDIB: dib.prefix(10)) == nil)
    }
}
