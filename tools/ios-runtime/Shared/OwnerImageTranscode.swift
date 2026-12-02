// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

/// On-device ImageIO HEIC/HEIF -> JPEG conversion for the embedded iOS owner journal app.
/// Keeps EXIF capture date, orientation, XMP and color profile while blocking oversized
/// pixel dimensions and disguised PDFs before decoding.
enum OwnerImageTranscode {
    static let maxInputBytes = 50 * 1024 * 1024
    static let maxOutputBytes = 50 * 1024 * 1024
    static let maxInputPixels: Int64 = 100_000_000
    static let defaultQuality: CGFloat = 0.90

    private static let chromeResourceNames: Set<String> = [
        "photos_icon.heic",
        "quotebubble.heic",
        "audioplaybutton.heic",
        "mediaplayicon.heic",
        "podcasticon.heic",
    ]

    /// True when `data` begins with an ISO-BMFF `ftyp` box declaring a HEIC/HEIF brand.
    static func looksLikeHEIC(_ data: Data) -> Bool {
        guard data.count >= 12 else { return false }
        let bytes = [UInt8](data.prefix(min(data.count, 64)))
        guard bytes[4] == 0x66, bytes[5] == 0x74, bytes[6] == 0x79, bytes[7] == 0x70 else {
            return false
        }
        func isHEICBrand(_ slice: ArraySlice<UInt8>) -> Bool {
            guard slice.count == 4, let s = String(bytes: slice, encoding: .ascii) else { return false }
            return ["heic", "heix", "hevc", "hevx", "heim", "heis", "mif1", "msf1"].contains(s)
        }
        if isHEICBrand(bytes[8..<12]) { return true }
        let boxLen = Int(UInt32(bytes[0]) << 24 | UInt32(bytes[1]) << 16 | UInt32(bytes[2]) << 8 | UInt32(bytes[3]))
        let end = min(boxLen, bytes.count)
        var offset = 16
        while offset + 4 <= end {
            if isHEICBrand(bytes[offset..<(offset + 4)]) { return true }
            offset += 4
        }
        return false
    }

    static func jpegFilename(for filename: String) -> String {
        let trimmed = filename.trimmingCharacters(in: .whitespacesAndNewlines)
        let base = (trimmed as NSString).deletingPathExtension
        return (base.isEmpty ? "photo" : base) + ".jpg"
    }

    static func transcodeHEICToJPEG(
        _ data: Data,
        quality: CGFloat = defaultQuality,
        maxPixels: Int64 = maxInputPixels
    ) -> Data? {
        guard !data.isEmpty, data.count <= maxInputBytes else { return nil }
        // Reject PDFs masquerading as image uploads.
        if data.count >= 5,
           data[data.startIndex] == 0x25,
           data[data.index(after: data.startIndex)] == 0x50,
           data[data.index(data.startIndex, offsetBy: 2)] == 0x44,
           data[data.index(data.startIndex, offsetBy: 3)] == 0x46,
           data[data.index(data.startIndex, offsetBy: 4)] == 0x2D {
            return nil
        }
        let sourceOptions: [CFString: Any] = [
            kCGImageSourceShouldCache: false,
            kCGImageSourceShouldCacheImmediately: false,
        ]
        guard let source = CGImageSourceCreateWithData(data as CFData, sourceOptions as CFDictionary),
              CGImageSourceGetCount(source) > 0 else {
            return nil
        }
        if CGImageSourceGetType(source) == UTType.pdf.identifier as CFString {
            return nil
        }
        let primary = CGImageSourceGetPrimaryImageIndex(source)
        guard let props = CGImageSourceCopyPropertiesAtIndex(source, primary, nil) as? [CFString: Any],
              let width = (props[kCGImagePropertyPixelWidth] as? NSNumber)?.int64Value,
              let height = (props[kCGImagePropertyPixelHeight] as? NSNumber)?.int64Value,
              width > 0, height > 0 else {
            return nil
        }
        let (pixels, overflow) = width.multipliedReportingOverflow(by: height)
        if overflow || pixels > maxPixels { return nil }

        let out = NSMutableData()
        guard let destination = CGImageDestinationCreateWithData(
            out as CFMutableData,
            UTType.jpeg.identifier as CFString,
            1,
            nil
        ) else {
            return nil
        }
        let options: [CFString: Any] = [
            kCGImageDestinationLossyCompressionQuality: quality,
        ]
        CGImageDestinationAddImageFromSource(destination, source, primary, options as CFDictionary)
        guard CGImageDestinationFinalize(destination), out.length >= 3, out.length <= maxOutputBytes else {
            return nil
        }
        let jpeg = out as Data
        guard jpeg[jpeg.startIndex] == 0xFF,
              jpeg[jpeg.index(after: jpeg.startIndex)] == 0xD8,
              jpeg[jpeg.index(jpeg.startIndex, offsetBy: 2)] == 0xFF else {
            return nil
        }
        return jpeg
    }

    /// Converts `.heic`/`.heif` photos and Apple's HEIC-bytes-named-`.jpeg`/`.jpg` photos inside
    /// a copied `AppleJournalEntries` directory into JPEG in place, preserving mtimes and updating
    /// `Entries/*.html` references for renamed `.heic`/`.heif` files.
    @discardableResult
    static func convertAppleJournalFolderHEICs(at root: URL, continues: () -> Bool = { true }) -> Int {
        guard continues(), let layout = discoverAppleJournalLayout(at: root) else { return 0 }
        let fm = FileManager.default
        guard let resourceItems = try? fm.contentsOfDirectory(
            at: layout.resourcesDir,
            includingPropertiesForKeys: [.isRegularFileKey, .isSymbolicLinkKey, .fileSizeKey, .contentModificationDateKey],
            options: [.skipsHiddenFiles]
        ) else {
            return 0
        }

        var existingLowerNames = Set(resourceItems.map { $0.lastPathComponent.lowercased() })
        var renames: [(from: String, to: String)] = []
        var convertedCount = 0

        for item in resourceItems.sorted(by: { $0.lastPathComponent < $1.lastPathComponent }) {
            guard continues() else { return convertedCount }
            autoreleasepool {
                let name = item.lastPathComponent
                let lower = name.lowercased()
                guard !chromeResourceNames.contains(lower) else { return }
                let ext = (name as NSString).pathExtension.lowercased()
                guard ["heic", "heif", "jpg", "jpeg"].contains(ext) else { return }
                guard let values = try? item.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey, .fileSizeKey, .contentModificationDateKey]),
                      values.isSymbolicLink != true,
                      values.isRegularFile == true,
                      let size = values.fileSize,
                      size > 0, size <= maxInputBytes else {
                    return
                }
                guard let raw = try? Data(contentsOf: item, options: [.mappedIfSafe]) else { return }
                let isHEICExt = (ext == "heic" || ext == "heif")
                guard isHEICExt || looksLikeHEIC(raw) else { return }
                guard let jpeg = transcodeHEICToJPEG(raw) else { return }

                let targetURL: URL
                let targetName: String
                if isHEICExt {
                    targetName = allocateJPEGName(from: name, existingLowerNames: &existingLowerNames)
                    targetURL = layout.resourcesDir.appendingPathComponent(targetName)
                } else {
                    targetName = name
                    targetURL = item
                }

                do {
                    try jpeg.write(to: targetURL, options: .atomic)
                    if let mtime = values.contentModificationDate {
                        try? fm.setAttributes([.modificationDate: mtime], ofItemAtPath: targetURL.path)
                    }
                    if targetURL != item {
                        try? fm.removeItem(at: item)
                        renames.append((from: name, to: targetName))
                    }
                    convertedCount += 1
                } catch {
                    if targetURL != item {
                        try? fm.removeItem(at: targetURL)
                    }
                }
            }
        }

        if !renames.isEmpty,
           let htmlItems = try? fm.contentsOfDirectory(
               at: layout.entriesDir,
               includingPropertiesForKeys: [.isRegularFileKey, .isSymbolicLinkKey, .contentModificationDateKey],
               options: [.skipsHiddenFiles]
           ) {
            for htmlURL in htmlItems {
                autoreleasepool {
                    let ext = htmlURL.pathExtension.lowercased()
                    guard ext == "html" || ext == "htm" else { return }
                    guard let values = try? htmlURL.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey, .contentModificationDateKey]),
                          values.isSymbolicLink != true,
                          values.isRegularFile == true,
                          let data = try? Data(contentsOf: htmlURL),
                          var text = String(data: data, encoding: .utf8) else {
                        return
                    }
                    let original = text
                    for pair in renames {
                        text = rewriteResourceRef(in: text, from: pair.from, to: pair.to)
                    }
                    guard text != original else { return }
                    try? Data(text.utf8).write(to: htmlURL, options: .atomic)
                    if let mtime = values.contentModificationDate {
                        try? fm.setAttributes([.modificationDate: mtime], ofItemAtPath: htmlURL.path)
                    }
                }
            }
        }

        return convertedCount
    }

    private static func discoverAppleJournalLayout(at root: URL) -> (entriesDir: URL, resourcesDir: URL)? {
        func check(_ base: URL) -> (entriesDir: URL, resourcesDir: URL)? {
            let entries = base.appendingPathComponent("Entries", isDirectory: true)
            let resources = base.appendingPathComponent("Resources", isDirectory: true)
            var isEntriesDir: ObjCBool = false
            var isResourcesDir: ObjCBool = false
            let fm = FileManager.default
            guard fm.fileExists(atPath: entries.path, isDirectory: &isEntriesDir), isEntriesDir.boolValue,
                  fm.fileExists(atPath: resources.path, isDirectory: &isResourcesDir), isResourcesDir.boolValue else {
                return nil
            }
            return (entries, resources)
        }
        if let direct = check(root) { return direct }
        guard let children = try? FileManager.default.contentsOfDirectory(
            at: root,
            includingPropertiesForKeys: [.isDirectoryKey, .isSymbolicLinkKey],
            options: [.skipsHiddenFiles]
        ) else {
            return nil
        }
        let dirs = children.filter { url in
            let vals = try? url.resourceValues(forKeys: [.isDirectoryKey, .isSymbolicLinkKey])
            return vals?.isSymbolicLink != true && vals?.isDirectory == true
        }
        if dirs.count == 1 {
            return check(dirs[0])
        }
        return nil
    }

    private static func allocateJPEGName(from originalName: String, existingLowerNames: inout Set<String>) -> String {
        let stem = (originalName as NSString).deletingPathExtension
        let base = stem.isEmpty ? "photo" : stem
        var candidate = "\(base).jpg"
        if existingLowerNames.insert(candidate.lowercased()).inserted {
            return candidate
        }
        var suffix = 1
        while true {
            candidate = suffix == 1 ? "\(base)_converted.jpg" : "\(base)_converted_\(suffix).jpg"
            if existingLowerNames.insert(candidate.lowercased()).inserted {
                return candidate
            }
            suffix += 1
        }
    }

    private static func rewriteResourceRef(in html: String, from oldName: String, to newName: String) -> String {
        let oldEncoded = oldName.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? oldName
        let newEncoded = newName.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? newName
        var updated = html
        for (oldToken, newToken) in [
            ("Resources/\(oldName)", "Resources/\(newName)"),
            ("Resources/\(oldEncoded)", "Resources/\(newEncoded)"),
        ] {
            if oldToken != newToken {
                updated = updated.replacingOccurrences(of: oldToken, with: newToken)
            }
        }
        return updated
    }
}
