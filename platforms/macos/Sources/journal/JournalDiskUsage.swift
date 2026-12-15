// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation

struct JournalDiskUsage: Sendable {
    func calculateBytes(under root: URL) async -> Int64? {
        await Self.calculateBytes(under: root)
    }

    static func calculateBytes(under root: URL) async -> Int64? {
        await calculateBytes(under: root, onEntry: nil)
    }

    static func calculateBytes(
        under root: URL,
        onEntry: (@Sendable (URL) -> Void)?
    ) async -> Int64? {
        if Task.isCancelled { return nil }
        let result = await withTaskGroup(of: Int64?.self) { group -> Int64? in
            let added = group.addTaskUnlessCancelled(priority: .utility) { () -> Int64? in
                if Task.isCancelled { return nil }
                let fm = FileManager.default
                var isDirectory: ObjCBool = false
                guard fm.fileExists(atPath: root.path, isDirectory: &isDirectory),
                      isDirectory.boolValue,
                      fm.isReadableFile(atPath: root.path),
                      let enumerator = fm.enumerator(
                          at: root,
                          includingPropertiesForKeys: [.fileSizeKey, .isRegularFileKey],
                          options: [.skipsHiddenFiles]
                      ) else {
                    return nil
                }

                var totalSize: Int64 = 0
                while let fileURL = enumerator.nextObject() as? URL {
                    if Task.isCancelled { return nil }
                    onEntry?(fileURL)
                    if Task.isCancelled { return nil }
                    guard let values = try? fileURL.resourceValues(forKeys: [.fileSizeKey, .isRegularFileKey]),
                          values.isRegularFile == true,
                          let fileSize = values.fileSize else {
                        continue
                    }
                    totalSize += Int64(fileSize)
                }
                return Task.isCancelled ? nil : totalSize
            }
            guard added else { return nil }
            return (await group.next()) ?? nil
        }
        return Task.isCancelled ? nil : result
    }
}
