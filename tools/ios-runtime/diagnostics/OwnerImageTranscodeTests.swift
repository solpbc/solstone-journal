// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

@main
enum OwnerImageTranscodeTests {
    private static func fail(_ message: String) -> Never {
        fputs("FAIL: \(message)\n", stderr)
        exit(1)
    }

    private static func expect(_ condition: Bool, _ message: String) {
        if !condition { fail(message) }
    }

    private static func makeHEIC(width: Int, height: Int, exifDate: String?, orientation: Int?) -> Data {
        let cs = CGColorSpaceCreateDeviceRGB()
        guard let ctx = CGContext(
            data: nil,
            width: width,
            height: height,
            bitsPerComponent: 8,
            bytesPerRow: 0,
            space: cs,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else {
            fail("failed to create CGContext")
        }
        ctx.setFillColor(CGColor(red: 0.15, green: 0.5, blue: 0.85, alpha: 1))
        ctx.fill(CGRect(x: 0, y: 0, width: width, height: height))
        guard let image = ctx.makeImage() else { fail("failed to create CGImage") }
        let out = NSMutableData()
        guard let dst = CGImageDestinationCreateWithData(out as CFMutableData, UTType.heic.identifier as CFString, 1, nil) else {
            fail("failed to create HEIC destination")
        }
        var props: [CFString: Any] = [:]
        if let exifDate {
            props[kCGImagePropertyExifDictionary] = [kCGImagePropertyExifDateTimeOriginal: exifDate]
        }
        if let orientation {
            props[kCGImagePropertyOrientation] = orientation
        }
        CGImageDestinationAddImage(dst, image, props.isEmpty ? nil : (props as CFDictionary))
        expect(CGImageDestinationFinalize(dst), "HEIC finalize failed")
        return out as Data
    }

    static func main() {
        // 1. Direct HEIC -> JPEG preserves EXIF capture date and orientation, rejects PDFs and oversized pixels.
        let heic = makeHEIC(width: 32, height: 24, exifDate: "2026:12:01 09:30:00", orientation: 6)
        expect(OwnerImageTranscode.looksLikeHEIC(heic), "expected HEIC magic detection")
        guard let jpeg = OwnerImageTranscode.transcodeHEICToJPEG(heic) else {
            fail("transcodeHEICToJPEG returned nil for valid HEIC")
        }
        expect(Array(jpeg.prefix(3)) == [0xFF, 0xD8, 0xFF], "output must be genuine JPEG")
        guard let src = CGImageSourceCreateWithData(jpeg as CFData, nil),
              let props = CGImageSourceCopyPropertiesAtIndex(src, 0, nil) as? [CFString: Any],
              let exif = props[kCGImagePropertyExifDictionary] as? [CFString: Any] else {
            fail("missing EXIF on converted JPEG")
        }
        expect(exif[kCGImagePropertyExifDateTimeOriginal] as? String == "2026:12:01 09:30:00", "EXIF date must be preserved")
        expect((props[kCGImagePropertyOrientation] as? NSNumber)?.intValue == 6, "orientation must be preserved")
        expect(OwnerImageTranscode.transcodeHEICToJPEG(heic, maxPixels: 100) == nil, "over-pixel image must be rejected")
        expect(OwnerImageTranscode.transcodeHEICToJPEG(Data("%PDF-1.7\n%fake\n".utf8)) == nil, "PDF must be rejected")
        expect(OwnerImageTranscode.jpegFilename(for: "IMG_1234.HEIC") == "IMG_1234.jpg", "jpegFilename normalization")

        // 2. Copied AppleJournalEntries folder converts .heic and HEIC-named-.jpeg, skips chrome icons, rewrites HTML.
        let tempRoot = FileManager.default.temporaryDirectory
            .appendingPathComponent("owner-image-transcode-test-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: tempRoot) }
        let entriesDir = tempRoot.appendingPathComponent("Entries", isDirectory: true)
        let resourcesDir = tempRoot.appendingPathComponent("Resources", isDirectory: true)
        try! FileManager.default.createDirectory(at: entriesDir, withIntermediateDirectories: true)
        try! FileManager.default.createDirectory(at: resourcesDir, withIntermediateDirectories: true)

        try! heic.write(to: resourcesDir.appendingPathComponent("REAL.heic"))
        try! heic.write(to: resourcesDir.appendingPathComponent("MISNAMED.jpeg"))
        try! heic.write(to: resourcesDir.appendingPathComponent("photos_icon.heic"))
        let htmlURL = entriesDir.appendingPathComponent("2026-12-01.html")
        try! Data("""
        <img src="../Resources/REAL.heic"><img src="../Resources/MISNAMED.jpeg"><img src="../Resources/photos_icon.heic">
        """.utf8).write(to: htmlURL)

        let converted = OwnerImageTranscode.convertAppleJournalFolderHEICs(at: tempRoot)
        expect(converted == 2, "expected 2 converted photos, got \(converted)")
        expect(!FileManager.default.fileExists(atPath: resourcesDir.appendingPathComponent("REAL.heic").path), "old .heic should be removed")
        let realJPG = try! Data(contentsOf: resourcesDir.appendingPathComponent("REAL.jpg"))
        expect(Array(realJPG.prefix(3)) == [0xFF, 0xD8, 0xFF], "REAL.jpg must be JPEG")
        let fixedMisnamed = try! Data(contentsOf: resourcesDir.appendingPathComponent("MISNAMED.jpeg"))
        expect(Array(fixedMisnamed.prefix(3)) == [0xFF, 0xD8, 0xFF], "MISNAMED.jpeg must be overwritten with JPEG")
        expect(FileManager.default.fileExists(atPath: resourcesDir.appendingPathComponent("photos_icon.heic").path), "chrome icon should stay untouched")
        let updatedHTML = try! String(contentsOf: htmlURL, encoding: .utf8)
        expect(updatedHTML.contains("../Resources/REAL.jpg"), "HTML must point to REAL.jpg")
        expect(updatedHTML.contains("../Resources/MISNAMED.jpeg"), "HTML must keep MISNAMED.jpeg")

        print("owner-image-transcode-check: ok")
    }
}
