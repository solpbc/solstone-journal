// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Darwin
import Foundation
import ServiceManagement
import Testing
@testable import journal

@MainActor
@Suite("JournalDiskUsage")
struct JournalDiskUsageTests {
    @Test func calculateBytesSumsRegularFilesAndSkipsHiddenFiles() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data(repeating: 0x01, count: 7).write(to: root.appendingPathComponent("one.txt"))
        let nested = root.appendingPathComponent("nested", isDirectory: true)
        try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: true)
        try Data(repeating: 0x02, count: 11).write(to: nested.appendingPathComponent("two.txt"))
        try Data(repeating: 0x03, count: 13).write(to: root.appendingPathComponent(".hidden"))

        let bytes = await JournalDiskUsage.calculateBytes(under: root)

        #expect(bytes == 18)
    }

    @Test func calculateBytesDistinguishesEmptyDirectoryFromMissingOrCancelled() async throws {
        let empty = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: empty) }
        #expect(await JournalDiskUsage.calculateBytes(under: empty) == 0)

        let missing = empty.appendingPathComponent("does-not-exist", isDirectory: true)
        #expect(await JournalDiskUsage.calculateBytes(under: missing) == nil)

        let preCancelled = Task<Int64?, Never> {
            withUnsafeCurrentTask { $0?.cancel() }
            return await JournalDiskUsage.calculateBytes(under: empty)
        }
        #expect(await preCancelled.value == nil)
    }

    @Test func calculateBytesStopsEarlyOnMidWalkCancellation() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        for index in 0..<20 {
            try Data(repeating: 0x01, count: 5).write(to: root.appendingPathComponent("file-\(index).txt"))
        }

        // Negative twin: uncancelled walk sums all 20 files.
        #expect(await JournalDiskUsage.calculateBytes(under: root) == 100)

        let visits = VisitCounter()
        let taskHolder = TaskBox()
        let task = Task<Int64?, Never> {
            await JournalDiskUsage.calculateBytes(under: root) { _ in
                if visits.increment() == 1 {
                    taskHolder.cancel()
                }
            }
        }
        taskHolder.set(task)

        let result = await task.value
        #expect(result == nil)
        #expect(visits.value < 20)
    }

    @Test func calculateBytesBulkMatchesFileManagerAcrossMixedTreeWithZeroFallbacks() async throws {
        let workspace = try makeTemporaryDirectory()
        let unreadableChild = workspace.appendingPathComponent("tree/unreadable-child", isDirectory: true)
        let unreadableRoot = workspace.appendingPathComponent("unreadable-root", isDirectory: true)
        defer {
            _ = chmod(unreadableChild.path, 0o700)
            _ = chmod(unreadableRoot.path, 0o700)
            try? FileManager.default.removeItem(at: workspace)
        }

        let root = workspace.appendingPathComponent("tree", isDirectory: true)
        let nested = root.appendingPathComponent("nested", isDirectory: true)
        let emptyDir = root.appendingPathComponent("empty", isDirectory: true)
        let hiddenDotDir = root.appendingPathComponent(".dot-dir", isDirectory: true)
        let hiddenFlagDir = root.appendingPathComponent("uf-hidden-dir", isDirectory: true)
        let outsideDir = workspace.appendingPathComponent("outside", isDirectory: true)
        for dir in [root, nested, emptyDir, hiddenDotDir, hiddenFlagDir, unreadableChild, unreadableRoot, outsideDir] {
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        }

        // Counted regular files: 7 + 11 + 19 = 37 bytes.
        try Data(repeating: 0x01, count: 7).write(to: root.appendingPathComponent("a.bin"))
        try Data(repeating: 0x02, count: 11).write(to: nested.appendingPathComponent("b.bin"))
        try Data(repeating: 0x03, count: 19).write(to: nested.appendingPathComponent("c.bin"))

        // Skipped dot-hidden file and files inside dot-hidden directory.
        try Data(repeating: 0x04, count: 100).write(to: root.appendingPathComponent(".dot-file"))
        try Data(repeating: 0x05, count: 200).write(to: hiddenDotDir.appendingPathComponent("inside-dot.bin"))

        // Skipped BSD UF_HIDDEN file and files inside UF_HIDDEN directory.
        let hiddenFlagFile = root.appendingPathComponent("uf-hidden.bin")
        try Data(repeating: 0x06, count: 300).write(to: hiddenFlagFile)
        try Data(repeating: 0x07, count: 400).write(to: hiddenFlagDir.appendingPathComponent("inside-uf.bin"))
        #expect(chflags(hiddenFlagFile.path, UInt32(UF_HIDDEN)) == 0)
        #expect(chflags(hiddenFlagDir.path, UInt32(UF_HIDDEN)) == 0)

        // Skipped symlinks (to outside file, to outside dir, and directory cycle).
        let outsideFile = outsideDir.appendingPathComponent("outside.bin")
        try Data(repeating: 0x08, count: 500).write(to: outsideFile)
        try FileManager.default.createSymbolicLink(
            at: root.appendingPathComponent("link-file"),
            withDestinationURL: outsideFile
        )
        try FileManager.default.createSymbolicLink(
            at: root.appendingPathComponent("link-dir"),
            withDestinationURL: outsideDir
        )
        try FileManager.default.createSymbolicLink(
            at: nested.appendingPathComponent("cycle"),
            withDestinationURL: root
        )

        // Skipped FIFO special file.
        let fifoPath = root.appendingPathComponent("pipe.fifo").path
        #expect(mkfifo(fifoPath, 0o600) == 0)

        // Unreadable child directory must be skipped without failing the root walk.
        try Data(repeating: 0x09, count: 600).write(to: unreadableChild.appendingPathComponent("secret.bin"))
        #expect(chmod(unreadableChild.path, 0o000) == 0)

        // Main mixed tree walk (onEntry: nil production path).
        let detailed = try #require(await JournalDiskUsage.calculateBytesDetailed(under: root))
        let fmBytes = try #require(JournalDiskUsage.calculateBytesWithFileManager(under: root))
        #expect(detailed.bytes == 37)
        #expect(detailed.fallbackCount == 0)
        #expect(detailed.bytes == fmBytes)

        // Symlinked root points to a real directory and matches across both bulk and FileManager paths.
        let rootSymlink = workspace.appendingPathComponent("root-link", isDirectory: true)
        try FileManager.default.createSymbolicLink(at: rootSymlink, withDestinationURL: root)
        let symDetailed = try #require(await JournalDiskUsage.calculateBytesDetailed(under: rootSymlink))
        let symFM = try #require(JournalDiskUsage.calculateBytesWithFileManager(under: rootSymlink))
        #expect(symDetailed.bytes == 37)
        #expect(symDetailed.fallbackCount == 0)
        #expect(symDetailed.bytes == symFM)

        // Unreadable root, regular file root, and non-file URL all return nil.
        #expect(chmod(unreadableRoot.path, 0o000) == 0)
        #expect(await JournalDiskUsage.calculateBytesDetailed(under: unreadableRoot) == nil)
        #expect(JournalDiskUsage.calculateBytesWithFileManager(under: unreadableRoot) == nil)
        #expect(await JournalDiskUsage.calculateBytesDetailed(under: outsideFile) == nil)
        #expect(await JournalDiskUsage.calculateBytesDetailed(under: URL(string: "https://example.com/tmp")!) == nil)

        // onEntry receives valid non-hidden child URLs and skips dot-hidden and UF_HIDDEN items.
        let visitedNames = VisitedNamesBox()
        let withCallback = try #require(
            await JournalDiskUsage.calculateBytes(under: root) { url in
                visitedNames.append(url.lastPathComponent)
            }
        )
        #expect(withCallback == 37)
        let names = visitedNames.snapshot()
        #expect(names.contains("a.bin"))
        #expect(names.contains("b.bin"))
        #expect(!names.contains(".dot-file"))
        #expect(!names.contains(".dot-dir"))
        #expect(!names.contains("uf-hidden.bin"))
        #expect(!names.contains("uf-hidden-dir"))
    }

    @Test func calculateBytesMultiBatchLoopingERangeAndMidDirectoryFallbackAvoidDoubleCounting() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let subA = root.appendingPathComponent("a-sub", isDirectory: true)
        let subZ = root.appendingPathComponent("z-sub", isDirectory: true)
        try FileManager.default.createDirectory(at: subA, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: subZ, withIntermediateDirectories: true)

        var expected: Int64 = 0
        for index in 0..<24 {
            let size = 10 + index
            try Data(repeating: 0x0A, count: size).write(to: root.appendingPathComponent("top-\(index).dat"))
            expected += Int64(size)
        }
        for (dir, base) in [(subA, 25), (subZ, 40)] {
            for index in 0..<4 {
                let size = base + index
                try Data(repeating: 0x0B, count: size).write(to: dir.appendingPathComponent("sub-\(index).dat"))
                expected += Int64(size)
            }
        }

        // Small buffer forces multiple getattrlistbulk syscalls per directory with zero fallbacks.
        let multiBatch = try #require(
            await JournalDiskUsage.calculateBytesDetailed(under: root, bufferSize: 256)
        )
        #expect(multiBatch.bytes == expected)
        #expect(multiBatch.fallbackCount == 0)

        // Tiny buffer forces ERANGE -> FileManager fallback and still sums exact bytes.
        let erangeFallback = try #require(
            await JournalDiskUsage.calculateBytesDetailed(under: root, bufferSize: 16)
        )
        #expect(erangeFallback.bytes == expected)
        #expect(erangeFallback.fallbackCount >= 1)

        // Mid-directory fallback triggered on batch 2 discards batch-1 staged bytes and subdirs (zero double-counting).
        let midDirFallback = try #require(
            await JournalDiskUsage.calculateBytesDetailed(under: root, bufferSize: 256, failBulkOnBatch: 2)
        )
        #expect(midDirFallback.bytes == expected)
        #expect(midDirFallback.fallbackCount == 1)

        // Cancellation during root fallback returns nil.
        let holder = TaskBox()
        let fallbackCancel = Task<Int64?, Never> {
            await JournalDiskUsage.calculateBytesDetailed(under: root, bufferSize: 16) { _ in
                holder.cancel()
            }?.bytes
        }
        holder.set(fallbackCancel)
        #expect(await fallbackCancel.value == nil)

        // Child-directory ERANGE fallback (root succeeds in bulk with short names; child has a
        // filename whose bulk record exceeds 128 bytes): exercises currentIsRoot == false accumulation
        // and cancellation inside child fallback.
        let childCaseRoot = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: childCaseRoot) }
        let childDir = childCaseRoot.appendingPathComponent("sub", isDirectory: true)
        try FileManager.default.createDirectory(at: childDir, withIntermediateDirectories: true)
        let longChildName = String(repeating: "x", count: 96) + ".dat"
        try Data(repeating: 0x0C, count: 17).write(to: childCaseRoot.appendingPathComponent("a.dat"))
        try Data(repeating: 0x0D, count: 43).write(to: childDir.appendingPathComponent(longChildName))

        let childFallback = try #require(
            await JournalDiskUsage.calculateBytesDetailed(under: childCaseRoot, bufferSize: 128)
        )
        #expect(childFallback.fallbackCount == 1)
        #expect(childFallback.bytes == 60)

        let childHolder = TaskBox()
        let childCancel = Task<Int64?, Never> {
            await JournalDiskUsage.calculateBytesDetailed(under: childCaseRoot, bufferSize: 128) { url in
                if url.lastPathComponent == longChildName {
                    childHolder.cancel()
                }
            }?.bytes
        }
        childHolder.set(childCancel)
        #expect(await childCancel.value == nil)
    }

    @Test func parseBulkBatchHandlesErrorsUnalignedOffTAndMalformedOrOmittedRecords() {
        // 1. Entry 1 has ATTR_CMN_ERROR != 0; Entry 2 is a valid VREG with off_t at 4-byte (mod 8 == 4) alignment.
        var validBuf: [UInt8] = []
        appendSyntheticBulkRecord(
            into: &validBuf,
            commonAttr: UInt32(ATTR_CMN_RETURNED_ATTRS) | UInt32(ATTR_CMN_ERROR),
            fileAttr: 0,
            errorCode: UInt32(EACCES),
            name: nil,
            objType: nil,
            flags: nil,
            dataLength: nil
        )
        let entry2Start = validBuf.count
        appendSyntheticBulkRecord(
            into: &validBuf,
            commonAttr: UInt32(ATTR_CMN_RETURNED_ATTRS) | UInt32(ATTR_CMN_NAME) | UInt32(ATTR_CMN_OBJTYPE) | UInt32(ATTR_CMN_FLAGS),
            fileAttr: UInt32(ATTR_FILE_DATALENGTH),
            errorCode: nil,
            name: "ok.bin",
            objType: VREG.rawValue,
            flags: 0,
            dataLength: 1_234_567_890
        )
        // Record 2 header layout: 4 (len) + 20 (attrset) + 8 (attrref) + 4 (objtype) + 4 (flags) = 40 bytes;
        // add a 4-byte shifted copy to guarantee testing mod-8 == 4 off_t alignment too.
        let parsed = validBuf.withUnsafeBytes { raw in
            JournalDiskUsage.parseBulkBatch(buffer: raw.baseAddress!, bufferSize: raw.count, entryCount: 2)
        }
        #expect(parsed == .parsed(bytes: 1_234_567_890, subdirectories: []))

        var shiftedBuf = [UInt8](repeating: 0, count: 4)
        shiftedBuf.append(contentsOf: validBuf[entry2Start...])
        let shiftedParsed = shiftedBuf.withUnsafeBytes { raw in
            JournalDiskUsage.parseBulkBatch(
                buffer: raw.baseAddress! + 4,
                bufferSize: shiftedBuf.count - 4,
                entryCount: 1
            )
        }
        #expect(shiftedParsed == .parsed(bytes: 1_234_567_890, subdirectories: []))

        // 2. Truncated recLen smaller than header -> .malformed.
        let truncLen: [UInt8] = [8, 0, 0, 0, 0, 0, 0, 0]
        let truncResult = truncLen.withUnsafeBytes { raw in
            JournalDiskUsage.parseBulkBatch(buffer: raw.baseAddress!, bufferSize: raw.count, entryCount: 1)
        }
        #expect(truncResult == .malformed)

        // 3. Out-of-bounds attr_dataoffset -> .malformed.
        var badOffsetBuf: [UInt8] = []
        appendSyntheticBulkRecord(
            into: &badOffsetBuf,
            commonAttr: UInt32(ATTR_CMN_RETURNED_ATTRS) | UInt32(ATTR_CMN_NAME) | UInt32(ATTR_CMN_OBJTYPE) | UInt32(ATTR_CMN_FLAGS),
            fileAttr: UInt32(ATTR_FILE_DATALENGTH),
            errorCode: nil,
            name: "x",
            objType: VREG.rawValue,
            flags: 0,
            dataLength: 10,
            corruptNameOffset: 9999
        )
        let badOffsetResult = badOffsetBuf.withUnsafeBytes { raw in
            JournalDiskUsage.parseBulkBatch(buffer: raw.baseAddress!, bufferSize: raw.count, entryCount: 1)
        }
        #expect(badOffsetResult == .malformed)

        // 4. Unterminated name -> .malformed.
        var noNulBuf: [UInt8] = []
        appendSyntheticBulkRecord(
            into: &noNulBuf,
            commonAttr: UInt32(ATTR_CMN_RETURNED_ATTRS) | UInt32(ATTR_CMN_NAME) | UInt32(ATTR_CMN_OBJTYPE) | UInt32(ATTR_CMN_FLAGS),
            fileAttr: UInt32(ATTR_FILE_DATALENGTH),
            errorCode: nil,
            name: "abc",
            objType: VREG.rawValue,
            flags: 0,
            dataLength: 10,
            omitNameNul: true
        )
        let noNulResult = noNulBuf.withUnsafeBytes { raw in
            JournalDiskUsage.parseBulkBatch(buffer: raw.baseAddress!, bufferSize: raw.count, entryCount: 1)
        }
        #expect(noNulResult == .malformed)

        // 5. Omitted ATTR_FILE_DATALENGTH on VREG -> .omittedAttributes.
        var omittedLenBuf: [UInt8] = []
        appendSyntheticBulkRecord(
            into: &omittedLenBuf,
            commonAttr: UInt32(ATTR_CMN_RETURNED_ATTRS) | UInt32(ATTR_CMN_NAME) | UInt32(ATTR_CMN_OBJTYPE) | UInt32(ATTR_CMN_FLAGS),
            fileAttr: 0,
            errorCode: nil,
            name: "no-len.bin",
            objType: VREG.rawValue,
            flags: 0,
            dataLength: nil
        )
        let omittedResult = omittedLenBuf.withUnsafeBytes { raw in
            JournalDiskUsage.parseBulkBatch(buffer: raw.baseAddress!, bufferSize: raw.count, entryCount: 1)
        }
        #expect(omittedResult == .omittedAttributes)
    }

    @Test func windowModelCachesDiskUsageUntilInvalidatedOrExpired() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let defaults = makeDefaults()
        defer { defaults.clear() }
        let config = JournalAppConfig(defaults: defaults.defaults, loginItemManager: DiskFakeLoginItemManager())
        config.journalRoot = root
        let clock = DateBox(Date(timeIntervalSince1970: 0))
        let counter = DiskCounter()
        let model = JournalWindowModel(
            config: config,
            supervisor: JournalSupervisor(),
            fetchDiskUsage: { _ in await counter.next() },
            now: { clock.value },
            diskCacheDuration: 30
        )

        await model.loadDiskUsageIfNeeded()
        await model.loadDiskUsageIfNeeded()
        #expect(model.diskUsageBytes == 10)
        #expect(await counter.count == 1)

        clock.value = Date(timeIntervalSince1970: 31)
        await model.loadDiskUsageIfNeeded()
        #expect(model.diskUsageBytes == 20)
        #expect(await counter.count == 2)

        model.invalidateDiskUsage()
        await model.loadDiskUsageIfNeeded()
        #expect(model.diskUsageBytes == 30)
        #expect(await counter.count == 3)
    }

    @Test func openingJournalPaneReusesCacheWithinDurationAndRefreshesAfterExpiryOrClockStepBack() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let defaults = makeDefaults()
        defer { defaults.clear() }
        let config = JournalAppConfig(defaults: defaults.defaults, loginItemManager: DiskFakeLoginItemManager())
        config.journalRoot = root
        let clock = DateBox(Date(timeIntervalSince1970: 100))
        let counter = DiskCounter()
        let model = JournalWindowModel(
            config: config,
            supervisor: JournalSupervisor(),
            fetchDiskUsage: { _ in await counter.next() },
            now: { clock.value },
            diskCacheDuration: 30
        )

        await model.openPane(.journal)?.value
        #expect(model.diskUsageBytes == 10)
        #expect(await counter.count == 1)

        clock.value = Date(timeIntervalSince1970: 110)
        await model.openPane(.journal)?.value
        #expect(model.diskUsageBytes == 10)
        #expect(await counter.count == 1)

        // Backward wall-clock step expires cache rather than pinning stale bytes.
        clock.value = Date(timeIntervalSince1970: 50)
        await model.openPane(.journal)?.value
        #expect(model.diskUsageBytes == 20)
        #expect(await counter.count == 2)

        // Forward TTL expiry refreshes.
        clock.value = Date(timeIntervalSince1970: 81)
        await model.openPane(.journal)?.value
        #expect(model.diskUsageBytes == 30)
        #expect(await counter.count == 3)
    }

    @Test func concurrentDiskUsageLoadsShareSingleInFlightWalk() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let defaults = makeDefaults()
        defer { defaults.clear() }
        let config = JournalAppConfig(defaults: defaults.defaults, loginItemManager: DiskFakeLoginItemManager())
        config.journalRoot = root
        let gate = PausedDiskFetch()
        let model = JournalWindowModel(
            config: config,
            supervisor: JournalSupervisor(),
            fetchDiskUsage: { url in await gate.fetch(url) }
        )

        let first = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 1)
        let second = Task { await model.loadDiskUsageIfNeeded() }
        await Task.yield()

        #expect(await gate.callCount == 1)
        #expect(model.diskUsageBytes == nil)

        await gate.resume(callNumber: 1, with: 42)
        await first.value
        await second.value

        #expect(await gate.callCount == 1)
        #expect(model.diskUsageBytes == 42)
    }

    @Test func rootSwitchDuringFirstWalkCancelsOldWalkAndPreservesNewInFlightDeduplication() async throws {
        let rootA = try makeTemporaryDirectory()
        let rootB = try makeTemporaryDirectory()
        defer {
            try? FileManager.default.removeItem(at: rootA)
            try? FileManager.default.removeItem(at: rootB)
        }
        let defaults = makeDefaults()
        defer { defaults.clear() }
        let config = JournalAppConfig(defaults: defaults.defaults, loginItemManager: DiskFakeLoginItemManager())
        config.journalRoot = rootA
        let gate = PausedDiskFetch()
        let model = JournalWindowModel(
            config: config,
            supervisor: JournalSupervisor(),
            fetchDiskUsage: { url in await gate.fetch(url) }
        )

        let walkA = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 1)

        // Switch root while the first walk (diskUsageCache == nil) is still suspended.
        config.journalRoot = rootB
        let walkB1 = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilCancelled(callNumber: 1)
        await gate.waitUntilStarted(callNumber: 2)

        // Release cancelled walk A with stale bytes while walk B is still suspended.
        await gate.resume(callNumber: 1, with: 111)
        await walkA.value
        #expect(model.diskUsageBytes == nil)

        // A second concurrent caller for rootB must still deduplicate onto walkB1 (proving walkA's defer did not clear walkB1's handle).
        let walkB2 = Task { await model.loadDiskUsageIfNeeded() }
        await Task.yield()
        #expect(await gate.callCount == 2)

        await gate.resume(callNumber: 2, with: 222)
        await walkB1.value
        await walkB2.value

        #expect(await gate.callCount == 2)
        #expect(model.diskUsageBytes == 222)
    }

    @Test func nilRootCancelsInFlightWalkAndBlocksStaleCommitEvenIfSameRootRestored() async throws {
        let rootA = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: rootA) }
        let defaults = makeDefaults()
        defer { defaults.clear() }
        let config = JournalAppConfig(defaults: defaults.defaults, loginItemManager: DiskFakeLoginItemManager())
        config.journalRoot = rootA
        let gate = PausedDiskFetch()
        let model = JournalWindowModel(
            config: config,
            supervisor: JournalSupervisor(),
            fetchDiskUsage: { url in await gate.fetch(url) }
        )

        // Seed a committed non-nil value first, then invalidate to start a second suspended walk.
        let initial = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 1)
        await gate.resume(callNumber: 1, with: 555)
        await initial.value
        #expect(model.diskUsageBytes == 555)

        model.invalidateDiskUsage()
        let walk2 = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 2)

        config.journalRoot = nil
        await model.loadDiskUsageIfNeeded()
        await gate.waitUntilCancelled(callNumber: 2)
        #expect(model.diskUsageBytes == nil)

        // Restore the same root before walk2 resolves; stale bytes must still be discarded.
        config.journalRoot = rootA
        await gate.resume(callNumber: 2, with: 777)
        await walk2.value
        #expect(model.diskUsageBytes == nil)
    }

    @Test func invalidateDuringWalkCancelsItAndNilResultClearsDisplayedBytesWithoutCaching() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let defaults = makeDefaults()
        defer { defaults.clear() }
        let config = JournalAppConfig(defaults: defaults.defaults, loginItemManager: DiskFakeLoginItemManager())
        config.journalRoot = root
        let gate = PausedDiskFetch()
        let model = JournalWindowModel(
            config: config,
            supervisor: JournalSupervisor(),
            fetchDiskUsage: { url in await gate.fetch(url) }
        )

        // Seed a committed value so we verify a subsequent uncancelled nil clears stale bytes.
        let seed = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 1)
        await gate.resume(callNumber: 1, with: 900)
        await seed.value
        #expect(model.diskUsageBytes == 900)

        model.invalidateDiskUsage()
        let walk2 = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 2)

        model.invalidateDiskUsage()
        await gate.waitUntilCancelled(callNumber: 2)

        // Walk 3 returns nil (e.g. unreadable root); must clear stale displayed bytes and not cache nil.
        let walk3 = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 3)
        await gate.resume(callNumber: 2, with: 100)
        await walk2.value
        await gate.resume(callNumber: 3, with: nil)
        await walk3.value
        #expect(model.diskUsageBytes == nil)

        // Walk 4 must re-fetch immediately since nil was not cached.
        let walk4 = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 4)
        await gate.resume(callNumber: 4, with: 300)
        await walk4.value
        #expect(model.diskUsageBytes == 300)
    }

    @Test func applyFirstRunLandingClearsAndCancelsDiskUsageEvenAtSamePath() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let defaults = makeDefaults()
        defer { defaults.clear() }
        let config = JournalAppConfig(defaults: defaults.defaults, loginItemManager: DiskFakeLoginItemManager())
        config.journalRoot = root
        let clock = DateBox(Date(timeIntervalSince1970: 0))
        let gate = PausedDiskFetch()
        let model = JournalWindowModel(
            config: config,
            supervisor: JournalSupervisor(),
            fetchDiskUsage: { url in await gate.fetch(url) },
            now: { clock.value },
            diskCacheDuration: 30
        )

        // 1. Cached bytes at same path are cleared and forced to re-fetch after landing.
        let first = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 1)
        await gate.resume(callNumber: 1, with: 500)
        await first.value
        #expect(model.diskUsageBytes == 500)

        // 2. Start an in-flight walk (after TTL expiry) and verify applyFirstRunLanding cancels it,
        // clears displayed bytes, and discards its stale return value.
        clock.value = Date(timeIntervalSince1970: 31)
        let inFlight = Task { await model.loadDiskUsageIfNeeded() }
        await gate.waitUntilStarted(callNumber: 2)

        model.applyFirstRunLanding()
        await gate.waitUntilCancelled(callNumber: 2)
        #expect(model.diskUsageBytes == nil)

        await gate.resume(callNumber: 2, with: 999)
        await inFlight.value
        #expect(model.diskUsageBytes == nil)

        // 3. Same path within 30 s must re-fetch fresh bytes after landing.
        let afterLanding = model.openPane(.journal)
        await gate.waitUntilStarted(callNumber: 3)
        await gate.resume(callNumber: 3, with: 50)
        await afterLanding?.value
        #expect(model.diskUsageBytes == 50)
        #expect(await gate.callCount == 3)
    }

    private func makeTemporaryDirectory() throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("journal-disk-tests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }
}

private final class VisitCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0

    var value: Int { lock.withLock { count } }

    func increment() -> Int {
        lock.withLock {
            count += 1
            return count
        }
    }
}

private final class TaskBox: @unchecked Sendable {
    private let lock = NSLock()
    private var task: Task<Int64?, Never>?
    private var shouldCancel = false

    func set(_ task: Task<Int64?, Never>) {
        let cancelNow: Bool = lock.withLock {
            self.task = task
            return shouldCancel
        }
        if cancelNow { task.cancel() }
    }

    func cancel() {
        let target: Task<Int64?, Never>? = lock.withLock {
            shouldCancel = true
            return task
        }
        target?.cancel()
    }
}

private actor PausedDiskFetch {
    private var calls = 0
    private var startWaiters: [Int: CheckedContinuation<Void, Never>] = [:]
    private var cancelWaiters: [Int: CheckedContinuation<Void, Never>] = [:]
    private var cancelledCalls: Set<Int> = []
    private var continuations: [Int: CheckedContinuation<Int64?, Never>] = [:]
    private var queuedResults: [Int: Int64?] = [:]

    var callCount: Int { calls }

    func fetch(_ url: URL) async -> Int64? {
        calls += 1
        let id = calls
        startWaiters.removeValue(forKey: id)?.resume()
        return await withTaskCancellationHandler {
            await withCheckedContinuation { continuation in
                if let queued = queuedResults.removeValue(forKey: id) {
                    continuation.resume(returning: queued)
                } else {
                    continuations[id] = continuation
                }
            }
        } onCancel: {
            Task { await self.markCancelled(id) }
        }
    }

    private func markCancelled(_ id: Int) {
        cancelledCalls.insert(id)
        cancelWaiters.removeValue(forKey: id)?.resume()
    }

    func waitUntilStarted(callNumber: Int) async {
        if calls >= callNumber { return }
        await withCheckedContinuation { continuation in
            if calls >= callNumber {
                continuation.resume()
            } else {
                startWaiters[callNumber] = continuation
            }
        }
    }

    func waitUntilCancelled(callNumber: Int) async {
        if cancelledCalls.contains(callNumber) { return }
        await withCheckedContinuation { continuation in
            if cancelledCalls.contains(callNumber) {
                continuation.resume()
            } else {
                cancelWaiters[callNumber] = continuation
            }
        }
    }

    func resume(callNumber: Int, with result: Int64?) {
        if let continuation = continuations.removeValue(forKey: callNumber) {
            continuation.resume(returning: result)
        } else {
            queuedResults[callNumber] = result
        }
    }
}

private actor DiskCounter {
    private var calls = 0

    var count: Int { calls }

    func next() -> Int64 {
        calls += 1
        return Int64(calls * 10)
    }
}

private final class DateBox: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: Date

    init(_ stored: Date) {
        self.stored = stored
    }

    var value: Date {
        get { lock.withLock { stored } }
        set { lock.withLock { stored = newValue } }
    }
}

private struct DefaultsFixture {
    let suiteName: String
    let defaults: UserDefaults

    func clear() {
        defaults.removePersistentDomain(forName: suiteName)
    }
}

private func makeDefaults() -> DefaultsFixture {
    let suiteName = "app.solstone.journal.disk-tests.\(UUID().uuidString)"
    let defaults = UserDefaults(suiteName: suiteName)!
    defaults.removePersistentDomain(forName: suiteName)
    return DefaultsFixture(suiteName: suiteName, defaults: defaults)
}

@MainActor
private final class DiskFakeLoginItemManager: LoginItemManaging {
    var status: SMAppService.Status = .notRegistered

    func register() throws {}
    func unregister() throws {}
    func unregisterAwaitingCompletion() async throws {}
}

private final class VisitedNamesBox: @unchecked Sendable {
    private let lock = NSLock()
    private var names: [String] = []

    func append(_ name: String) {
        lock.withLock { names.append(name) }
    }

    func snapshot() -> [String] {
        lock.withLock { names }
    }
}

private func appendBytes<T>(_ value: T, to buffer: inout [UInt8]) {
    var copy = value
    withUnsafeBytes(of: &copy) { buffer.append(contentsOf: $0) }
}

private func appendSyntheticBulkRecord(
    into buffer: inout [UInt8],
    commonAttr: UInt32,
    fileAttr: UInt32,
    errorCode: UInt32?,
    name: String?,
    objType: fsobj_type_t?,
    flags: UInt32?,
    dataLength: off_t?,
    corruptNameOffset: Int32? = nil,
    omitNameNul: Bool = false
) {
    let recordStart = buffer.count
    appendBytes(UInt32(0), to: &buffer) // placeholder recLen

    var attrSet = attribute_set_t()
    attrSet.commonattr = commonAttr
    attrSet.fileattr = fileAttr
    appendBytes(attrSet, to: &buffer)

    if let errorCode {
        appendBytes(errorCode, to: &buffer)
    }

    var nameRefPatchOffset: Int?
    if name != nil {
        nameRefPatchOffset = buffer.count
        appendBytes(attrreference_t(attr_dataoffset: 0, attr_length: 0), to: &buffer)
    }
    if let objType {
        appendBytes(objType, to: &buffer)
    }
    if let flags {
        appendBytes(flags, to: &buffer)
    }
    if let dataLength {
        appendBytes(dataLength, to: &buffer)
    }

    if let name, let nameRefPatchOffset {
        let nameStart = buffer.count
        var rawName = Array(name.utf8)
        if !omitNameNul { rawName.append(0) }
        buffer.append(contentsOf: rawName)
        let ref = attrreference_t(
            attr_dataoffset: corruptNameOffset ?? Int32(nameStart - nameRefPatchOffset),
            attr_length: UInt32(rawName.count)
        )
        var refCopy = ref
        withUnsafeBytes(of: &refCopy) { src in
            for i in 0..<src.count { buffer[nameRefPatchOffset + i] = src[i] }
        }
    }

    // Pad record length to 8-byte alignment like getattrlistbulk.
    while (buffer.count - recordStart) % 8 != 0 {
        buffer.append(0)
    }
    var recLen = UInt32(buffer.count - recordStart)
    withUnsafeBytes(of: &recLen) { src in
        for i in 0..<src.count { buffer[recordStart + i] = src[i] }
    }
}
