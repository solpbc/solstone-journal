// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Darwin
import Foundation

struct JournalDiskUsage: Sendable {
    struct WalkResult: Equatable, Sendable {
        let bytes: Int64
        let fallbackCount: Int
    }

    enum BulkBatchParseResult: Equatable, Sendable {
        case parsed(bytes: Int64, subdirectories: [[CChar]])
        case cancelled
        case malformed
        case omittedAttributes
    }

    private static let defaultBufferSize = 64 * 1024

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
        await calculateBytesDetailed(under: root, onEntry: onEntry)?.bytes
    }

    static func calculateBytesDetailed(
        under root: URL,
        bufferSize: Int = defaultBufferSize,
        failBulkOnBatch: Int? = nil,
        onEntry: (@Sendable (URL) -> Void)? = nil
    ) async -> WalkResult? {
        if Task.isCancelled { return nil }
        guard root.isFileURL else { return nil }
        let clampedBufferSize = max(bufferSize, MemoryLayout<UInt32>.size)
        let result = await withTaskGroup(of: WalkResult?.self) { group -> WalkResult? in
            let added = group.addTaskUnlessCancelled(priority: .utility) { () -> WalkResult? in
                walkSync(
                    under: root,
                    bufferSize: clampedBufferSize,
                    failBulkOnBatch: failBulkOnBatch,
                    onEntry: onEntry
                )
            }
            guard added else { return nil }
            return (await group.next()) ?? nil
        }
        return Task.isCancelled ? nil : result
    }

    /// Walks `root` with `getattrlistbulk(2)` to avoid allocating a kernel vnode per regular file.
    /// Falls back cleanly to `FileManager.enumerator` on volumes that do not support bulk attributes
    /// or omit required attribute bits. Explicit semantic boundaries: resolves a symlinked `root`
    /// consistently across both paths, skips dotfiles and `UF_HIDDEN` items (without querying legacy
    /// Finder `kIsInvisible` xattrs), and skips child paths exceeding `PATH_MAX`.
    private static func walkSync(
        under root: URL,
        bufferSize: Int,
        failBulkOnBatch: Int?,
        onEntry: (@Sendable (URL) -> Void)?
    ) -> WalkResult? {
        if Task.isCancelled { return nil }
        guard let rootPathBytes = fileSystemPathBytes(for: root) else { return nil }

        let buffer = UnsafeMutableRawPointer.allocate(byteCount: bufferSize, alignment: 8)
        defer { buffer.deallocate() }

        var attrList = attrlist()
        attrList.bitmapcount = UInt16(ATTR_BIT_MAP_COUNT)
        attrList.commonattr =
            UInt32(ATTR_CMN_RETURNED_ATTRS)
            | UInt32(ATTR_CMN_ERROR)
            | UInt32(ATTR_CMN_NAME)
            | UInt32(ATTR_CMN_OBJTYPE)
            | UInt32(ATTR_CMN_FLAGS)
        attrList.fileattr = UInt32(ATTR_FILE_DATALENGTH)

        var stack: [[CChar]] = [rootPathBytes]
        var totalSize: Int64 = 0
        var fallbackCount = 0
        var isRoot = true

        while let dirPathBytes = stack.popLast() {
            if Task.isCancelled { return nil }
            let openFlags: Int32 = isRoot
                ? (O_RDONLY | O_DIRECTORY | O_CLOEXEC)
                : (O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
            let dirfd = dirPathBytes.withUnsafeBufferPointer { ptr -> Int32 in
                guard let base = ptr.baseAddress else { return -1 }
                return Darwin.open(base, openFlags)
            }
            if dirfd < 0 {
                if isRoot { return nil }
                continue
            }

            let currentIsRoot = isRoot
            isRoot = false

            var dirBytes: Int64 = 0
            var dirSubdirs: [[CChar]] = []
            var needsFallback = false
            var fatalRootError = false
            var skipDirectory = false
            var batchNumber = 0

            while true {
                if Task.isCancelled {
                    Darwin.close(dirfd)
                    return nil
                }
                batchNumber += 1
                if let failBulkOnBatch, batchNumber == failBulkOnBatch {
                    needsFallback = true
                    break
                }

                let count = getattrlistbulk(dirfd, &attrList, buffer, bufferSize, 0)
                if count == 0 {
                    break
                }
                if count < 0 {
                    let err = errno
                    if err == EINTR { continue }
                    if err == ENOTSUP || err == EOPNOTSUPP || err == EINVAL || err == ERANGE || err == ENOSYS {
                        needsFallback = true
                    } else if currentIsRoot {
                        fatalRootError = true
                    } else {
                        skipDirectory = true
                    }
                    break
                }

                let entryCallback: (([CChar], Bool) -> Void)?
                if let onEntry {
                    entryCallback = { nameBytes, isDirectory in
                        let childPath = joinPathBytes(parent: dirPathBytes, childBytes: nameBytes)
                        if let childURL = makeURL(fromPathBytes: childPath, isDirectory: isDirectory) {
                            onEntry(childURL)
                        }
                    }
                } else {
                    entryCallback = nil
                }

                switch parseBulkBatch(
                    buffer: UnsafeRawPointer(buffer),
                    bufferSize: bufferSize,
                    entryCount: Int(count),
                    isCancelled: { Task.isCancelled },
                    onNonHiddenEntry: entryCallback
                ) {
                case .parsed(let batchBytes, let subNames):
                    dirBytes += batchBytes
                    for subName in subNames {
                        dirSubdirs.append(joinPathBytes(parent: dirPathBytes, childBytes: subName))
                    }
                case .cancelled:
                    Darwin.close(dirfd)
                    return nil
                case .malformed, .omittedAttributes:
                    needsFallback = true
                }

                if needsFallback { break }
            }

            Darwin.close(dirfd)

            if fatalRootError {
                return nil
            }
            if skipDirectory {
                continue
            }
            if needsFallback {
                // Discard staged dirBytes/dirSubdirs so a mid-directory fallback never double-counts.
                fallbackCount += 1
                guard let dirURL = makeURL(fromPathBytes: dirPathBytes, isDirectory: true) else {
                    if currentIsRoot { return nil }
                    continue
                }
                let subBytes = calculateBytesWithFileManager(under: dirURL, onEntry: onEntry)
                if Task.isCancelled { return nil }
                if let subBytes {
                    totalSize += subBytes
                } else if currentIsRoot {
                    return nil
                }
                continue
            }

            totalSize += dirBytes
            stack.append(contentsOf: dirSubdirs)
        }

        return Task.isCancelled ? nil : WalkResult(bytes: totalSize, fallbackCount: fallbackCount)
    }

    static func parseBulkBatch(
        buffer: UnsafeRawPointer,
        bufferSize: Int,
        entryCount: Int,
        isCancelled: () -> Bool = { false },
        onNonHiddenEntry: (([CChar], Bool) -> Void)? = nil
    ) -> BulkBatchParseResult {
        guard entryCount >= 0, bufferSize >= 0 else { return .malformed }
        let minRecordSize = MemoryLayout<UInt32>.size + MemoryLayout<attribute_set_t>.size
        var entryOffset = 0
        var batchBytes: Int64 = 0
        var subdirectories: [[CChar]] = []

        for _ in 0..<entryCount {
            if isCancelled() { return .cancelled }

            guard entryOffset <= bufferSize - MemoryLayout<UInt32>.size else { return .malformed }
            let rawRecordLength = (buffer + entryOffset).loadUnaligned(as: UInt32.self)
            let recordLength = Int(rawRecordLength)
            guard recordLength >= minRecordSize else { return .malformed }
            let (recordEnd, overflow) = entryOffset.addingReportingOverflow(recordLength)
            guard !overflow, recordEnd <= bufferSize else { return .malformed }

            var cursor = entryOffset + MemoryLayout<UInt32>.size
            let returned = (buffer + cursor).loadUnaligned(as: attribute_set_t.self)
            cursor += MemoryLayout<attribute_set_t>.size

            // Per GETATTRLISTBULK(2), ATTR_CMN_ERROR immediately follows ATTR_CMN_RETURNED_ATTRS.
            var entryError: UInt32 = 0
            if (returned.commonattr & UInt32(ATTR_CMN_ERROR)) != 0 {
                guard cursor <= recordEnd - MemoryLayout<UInt32>.size else { return .malformed }
                entryError = (buffer + cursor).loadUnaligned(as: UInt32.self)
                cursor += MemoryLayout<UInt32>.size
            }
            if entryError != 0 {
                entryOffset = recordEnd
                continue
            }

            // Remaining common attributes appear in ascending bit order: NAME, OBJTYPE, FLAGS.
            guard (returned.commonattr & UInt32(ATTR_CMN_NAME)) != 0 else { return .omittedAttributes }
            guard cursor <= recordEnd - MemoryLayout<attrreference_t>.size else { return .malformed }
            let nameFieldOffset = cursor
            let nameRef = (buffer + cursor).loadUnaligned(as: attrreference_t.self)
            cursor += MemoryLayout<attrreference_t>.size

            guard (returned.commonattr & UInt32(ATTR_CMN_OBJTYPE)) != 0 else { return .omittedAttributes }
            guard cursor <= recordEnd - MemoryLayout<fsobj_type_t>.size else { return .malformed }
            let objType = (buffer + cursor).loadUnaligned(as: fsobj_type_t.self)
            cursor += MemoryLayout<fsobj_type_t>.size

            guard (returned.commonattr & UInt32(ATTR_CMN_FLAGS)) != 0 else { return .omittedAttributes }
            guard cursor <= recordEnd - MemoryLayout<UInt32>.size else { return .malformed }
            let flags = (buffer + cursor).loadUnaligned(as: UInt32.self)
            cursor += MemoryLayout<UInt32>.size

            var hasDataLength = false
            var dataLength: off_t = 0
            if (returned.fileattr & UInt32(ATTR_FILE_DATALENGTH)) != 0 {
                guard cursor <= recordEnd - MemoryLayout<off_t>.size else { return .malformed }
                dataLength = (buffer + cursor).loadUnaligned(as: off_t.self)
                hasDataLength = true
                cursor += MemoryLayout<off_t>.size
            }

            // Validate name reference points strictly past fixed fields and within the record, with NUL terminator.
            let dataOffset = Int(nameRef.attr_dataoffset)
            let attrLength = Int(nameRef.attr_length)
            guard dataOffset >= MemoryLayout<attrreference_t>.size, attrLength > 0 else { return .malformed }
            let (nameStart, startOverflow) = nameFieldOffset.addingReportingOverflow(dataOffset)
            let (nameEnd, endOverflow) = nameStart.addingReportingOverflow(attrLength)
            guard !startOverflow, !endOverflow, nameStart >= cursor, nameEnd <= recordEnd else {
                return .malformed
            }

            let nameRaw = UnsafeRawBufferPointer(start: buffer + nameStart, count: attrLength)
            guard let nulIndex = nameRaw.firstIndex(of: 0), nulIndex > 0 else { return .malformed }

            // Skip ".", "..", dotfiles, and BSD UF_HIDDEN items.
            let firstByte = nameRaw[0]
            if firstByte == 0x2E || (flags & UInt32(UF_HIDDEN)) != 0 {
                entryOffset = recordEnd
                continue
            }

            var cachedNameBytes: [CChar]?
            if let onNonHiddenEntry {
                let nameBytes = copyNullTerminatedName(from: nameRaw, length: nulIndex)
                cachedNameBytes = nameBytes
                onNonHiddenEntry(nameBytes, objType == VDIR.rawValue)
                if isCancelled() { return .cancelled }
            }

            if objType == VREG.rawValue {
                guard hasDataLength else { return .omittedAttributes }
                if dataLength > 0 {
                    batchBytes += Int64(clamping: dataLength)
                }
            } else if objType == VDIR.rawValue {
                subdirectories.append(cachedNameBytes ?? copyNullTerminatedName(from: nameRaw, length: nulIndex))
            }

            entryOffset = recordEnd
        }

        return isCancelled() ? .cancelled : .parsed(bytes: batchBytes, subdirectories: subdirectories)
    }

    static func calculateBytesWithFileManager(
        under root: URL,
        onEntry: (@Sendable (URL) -> Void)? = nil
    ) -> Int64? {
        if Task.isCancelled { return nil }
        guard root.isFileURL else { return nil }
        let resolvedRoot = root.resolvingSymlinksInPath()
        let fm = FileManager.default
        var isDirectory: ObjCBool = false
        guard fm.fileExists(atPath: resolvedRoot.path, isDirectory: &isDirectory),
              isDirectory.boolValue,
              fm.isReadableFile(atPath: resolvedRoot.path),
              let enumerator = fm.enumerator(
                  at: resolvedRoot,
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

    private static func fileSystemPathBytes(for url: URL) -> [CChar]? {
        url.withUnsafeFileSystemRepresentation { ptr -> [CChar]? in
            guard let ptr else { return nil }
            let len = strlen(ptr)
            guard len > 0 else { return nil }
            var bytes = Array(UnsafeBufferPointer(start: ptr, count: len + 1))
            // Strip redundant trailing slashes except for "/".
            while bytes.count > 2, bytes[bytes.count - 2] == 0x2F {
                bytes.remove(at: bytes.count - 2)
            }
            return bytes
        }
    }

    private static func copyNullTerminatedName(from raw: UnsafeRawBufferPointer, length: Int) -> [CChar] {
        var bytes: [CChar] = []
        bytes.reserveCapacity(length + 1)
        for idx in 0..<length {
            bytes.append(CChar(bitPattern: raw[idx]))
        }
        bytes.append(0)
        return bytes
    }

    private static func joinPathBytes(parent: [CChar], childBytes: [CChar]) -> [CChar] {
        let parentLen = max(0, parent.count - 1)
        let childLen = max(0, childBytes.count - 1)
        let needsSlash = !(parentLen == 1 && parent[0] == 0x2F)
        var joined: [CChar] = []
        joined.reserveCapacity(parentLen + (needsSlash ? 1 : 0) + childLen + 1)
        joined.append(contentsOf: parent.prefix(parentLen))
        if needsSlash { joined.append(0x2F) }
        joined.append(contentsOf: childBytes.prefix(childLen))
        joined.append(0)
        return joined
    }

    private static func makeURL(fromPathBytes pathBytes: [CChar], isDirectory: Bool) -> URL? {
        pathBytes.withUnsafeBufferPointer { ptr -> URL? in
            guard let base = ptr.baseAddress, ptr.count > 1 else { return nil }
            return URL(fileURLWithFileSystemRepresentation: base, isDirectory: isDirectory, relativeTo: nil)
        }
    }
}
