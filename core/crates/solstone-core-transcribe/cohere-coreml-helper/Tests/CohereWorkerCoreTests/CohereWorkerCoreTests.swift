// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation
import XCTest
@testable import CohereWorkerCore

private struct Bytes: ByteSource {
    var data: Data
    mutating func read(_ count: Int) throws -> Data {
        let n = min(count, data.count)
        let out = data.prefix(n)
        data = data.dropFirst(n)
        return Data(out)
    }
}

private final class ScriptedTranscriber: WindowTranscriber {
    /// Decide each call's result from the samples' length and the settings.
    let script: (Int, Bool) -> WindowResult
    private(set) var calls: [(length: Int, antiLoop: Bool)] = []

    init(_ script: @escaping (Int, Bool) -> WindowResult) { self.script = script }

    func transcribe(_ samples: [Float], antiLoop: Bool) async throws -> WindowResult {
        calls.append((samples.count, antiLoop))
        return script(samples.count, antiLoop)
    }
}

private final class FakeEngine: HelperEngine {
    let transcriber: WindowTranscriber
    var loads = 0
    init(_ transcriber: WindowTranscriber) { self.transcriber = transcriber }
    func load(directory: URL, languageTag: String) async throws -> LoadedModelFacts {
        loads += 1
        return LoadedModelFacts(
            encoderComputeUnits: "cpu_and_neural_engine", decoderComputeUnits: "cpu_and_neural_engine",
            alignmentComputeUnits: "cpu_only", cacheLength: 256)
    }
}

private func leaf(_ text: String, _ words: [(String, Double, Double)], offset: Int = 0, length: Int = 32_000) -> DecodedLeaf {
    DecodedLeaf(
        offset: offset, length: length,
        result: WindowResult(text: text, words: words.map { TimedWord(word: $0.0, start: $0.1, end: $0.2) }, capped: false))
}

/// The host's `validate_decode_payload`, re-stated for the shapes the helper emits.
private func assertValidPayload(_ p: DecodePayload, samplesLen: Int, file: StaticString = #filePath, line: UInt = #line) {
    if p.text.isEmpty {
        XCTAssertTrue(p.fragments.isEmpty, file: file, line: line)
        return
    }
    let joined = p.fragments.map(\.join).joined()
    XCTAssertEqual(
        Array(joined.trimmingCharacters(in: .whitespaces).precomposedStringWithCanonicalMapping.unicodeScalars),
        Array(p.text.unicodeScalars), file: file, line: line)
    var previousEnd: UInt32 = 0
    for fragment in p.fragments {
        XCTAssertFalse(fragment.join.trimmingCharacters(in: .whitespaces).isEmpty, file: file, line: line)
        XCTAssertLessThanOrEqual(fragment.end_sample, UInt32(samplesLen), file: file, line: line)
        if p.precision == "word_interval" {
            XCTAssertGreaterThanOrEqual(fragment.start_sample, previousEnd, file: file, line: line)
            XCTAssertLessThan(fragment.start_sample, fragment.end_sample, file: file, line: line)
        }
        previousEnd = fragment.end_sample
    }
}

private func openRequest(dir: String, members: [CoreMlMember], language: String = "en") -> OpenRequest {
    OpenRequest(
        protocol_version: 1, adapter: "fluidaudio-cohere-v1", profile_id: "cohere-nano-coreml", model_dir: dir,
        model_revision: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f", decoder_variant: "v5int8", members: members,
        sample_rate: 16_000, max_window_samples: 320_000, language_tag: language)
}

final class FramingTests: XCTestCase {
    func testRoundTripAndCleanEOF() throws {
        let frame = Frame(kind: .closeRequest, header: Data("{}".utf8))
        var source = Bytes(data: encodeFrame(frame))
        XCTAssertEqual(try readRequestFrame(&source, openWindow: 10), frame)
        XCTAssertNil(try readRequestFrame(&source, openWindow: 10))
    }

    func testStateAndSizeChecksMatchTheHost() {
        func code(_ frame: Frame, _ window: UInt32?) -> ErrorCode? {
            var source = Bytes(data: encodeFrame(frame))
            do { _ = try readRequestFrame(&source, openWindow: window); return nil } catch let e as WorkerError {
                return e.code
            } catch { return .internalError }
        }
        let header = Data("{}".utf8)
        XCTAssertEqual(code(Frame(kind: .decodeRequest, header: header, body: Data(count: 4)), nil), .notReady)
        XCTAssertEqual(code(Frame(kind: .openRequest, header: header), 10), .alreadyOpen)
        XCTAssertEqual(code(Frame(kind: .decodeRequest, header: header, body: Data(count: 44)), 10), .tooLarge)
        XCTAssertEqual(code(Frame(kind: .readyResponse, header: header), 10), .badRequest)
        XCTAssertNil(code(Frame(kind: .decodeRequest, header: header, body: Data(count: 40)), 10))
        var truncated = Bytes(data: encodeFrame(Frame(kind: .closeRequest, header: header)).dropLast())
        XCTAssertThrowsError(try readRequestFrame(&truncated, openWindow: nil))
    }

    func testUnknownHeaderFieldsAreRefused() {
        let extra = Data(#"{"request_id":1,"profile_id":"p","sample_rate":16000,"samples_len":1,"audio_sha256":"x","sliding":true}"#.utf8)
        XCTAssertThrowsError(try decodeDecodeRequest(extra))
        let ok = Data(#"{"request_id":1,"profile_id":"p","sample_rate":16000,"samples_len":1,"audio_sha256":"x"}"#.utf8)
        XCTAssertEqual(try decodeDecodeRequest(ok).request_id, 1)
    }

    func testDecodeChecksDigestLengthAndFiniteness() throws {
        let open = openRequest(dir: "/m", members: [])
        var body = Data()
        for v: Float in [0.25, -0.5] { withUnsafeBytes(of: v.bitPattern.littleEndian) { body.append(contentsOf: $0) } }
        let good = DecodeRequest(request_id: 1, profile_id: open.profile_id, sample_rate: 16_000, samples_len: 2, audio_sha256: sha256Hex(body))
        XCTAssertEqual(try validateDecode(good, body: body, open: open), [0.25, -0.5])
        let badDigest = DecodeRequest(request_id: 1, profile_id: open.profile_id, sample_rate: 16_000, samples_len: 2, audio_sha256: String(repeating: "0", count: 64))
        XCTAssertThrowsError(try validateDecode(badDigest, body: body, open: open))
        var nan = Data()
        for v: Float in [.nan, 0] { withUnsafeBytes(of: v.bitPattern.littleEndian) { nan.append(contentsOf: $0) } }
        let nanReq = DecodeRequest(request_id: 1, profile_id: open.profile_id, sample_rate: 16_000, samples_len: 2, audio_sha256: sha256Hex(nan))
        XCTAssertThrowsError(try validateDecode(nanReq, body: nan, open: open))
    }
}

final class ModelSetTests: XCTestCase {
    private func fixture() throws -> (URL, [CoreMlMember]) {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        var members: [CoreMlMember] = []
        for path in pinnedModelPaths {
            let url = root.appendingPathComponent(path)
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            let data = Data(path.utf8)
            try data.write(to: url)
            members.append(CoreMlMember(path: path, size_bytes: UInt64(data.count), sha256: sha256Hex(data)))
        }
        return (root, members)
    }

    func testHostOpenRequestFixtureDecodesAndMatchesThePinnedSet() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/open-request.json")
        let request = try decodeOpenRequest(Data(contentsOf: url))
        XCTAssertNoThrow(try validateOpenRequest(request))
        XCTAssertEqual(request.members.map(\.path).sorted(), pinnedModelPaths)
    }

    func testPinnedSetIsTheV5Int8SetWithTimestamps() {
        XCTAssertEqual(Set(pinnedModelPaths).count, pinnedModelPaths.count)
        XCTAssertTrue(pinnedModelPaths.contains("cohere_decoder_cache_external_v5_int8.mlmodelc/weights/weight.bin"))
        XCTAssertTrue(pinnedModelPaths.contains("cohere_alignment_head.mlmodelc/weights/weight.bin"))
        XCTAssertFalse(pinnedModelPaths.contains { $0.contains("_v4") || $0.contains("_v5.mlmodelc") })
        XCTAssertTrue(pinnedModelPaths.allSatisfy(isSafeRelativeMemberPath))
    }

    func testVerifiedSetPassesAndReturnsDigests() throws {
        let (root, members) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        XCTAssertNoThrow(try validateOpenRequest(openRequest(dir: root.path, members: members)))
        XCTAssertEqual(try verifyModelFiles(directory: root, members: members), members)
    }

    func testAnyOtherSetIsRefusedBeforeLoading() throws {
        let (root, members) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        XCTAssertThrowsError(try validateOpenRequest(openRequest(dir: root.path, members: Array(members.dropLast()))))
        var v4 = members
        v4[0] = CoreMlMember(path: "cohere_decoder_cache_external_v4.mlmodelc/model.mil", size_bytes: 1, sha256: members[0].sha256)
        XCTAssertThrowsError(try validateOpenRequest(openRequest(dir: root.path, members: v4)))
        XCTAssertThrowsError(try validateOpenRequest(openRequest(dir: root.path, members: members, language: "xx")))
    }

    func testMissingCorruptOrLinkedFilesFailClosedWithoutTouchingFiles() throws {
        let (root, members) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        let fm = FileManager.default
        let target = root.appendingPathComponent(members[3].path)
        let original = try Data(contentsOf: target)

        try Data("tampered".utf8).write(to: target)
        XCTAssertThrowsError(try verifyModelFiles(directory: root, members: members))
        XCTAssertEqual(try Data(contentsOf: target), Data("tampered".utf8))

        try fm.removeItem(at: target)
        XCTAssertThrowsError(try verifyModelFiles(directory: root, members: members))
        XCTAssertFalse(fm.fileExists(atPath: target.path))

        let elsewhere = fm.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try original.write(to: elsewhere)
        defer { try? fm.removeItem(at: elsewhere) }
        try fm.createSymbolicLink(at: target, withDestinationURL: elsewhere)
        XCTAssertThrowsError(try verifyModelFiles(directory: root, members: members))
    }
}

final class PayloadTests: XCTestCase {
    func testWordsCarryPunctuationAndReconstructTheText() {
        let p = buildPayload(
            leaves: [leaf(" Hello, world. Done!", [("Hello", 0.10, 0.40), ("world", 0.50, 0.90), ("Done", 1.00, 1.30)])],
            samplesLen: 32_000, languageTag: "en")
        XCTAssertEqual(p.precision, "word_interval")
        XCTAssertEqual(p.text, "Hello, world. Done!")
        XCTAssertEqual(p.fragments.map(\.join), ["Hello", ", world", ". Done!"])
        XCTAssertEqual(p.fragments.map(\.start_sample), [1_600, 8_000, 16_000])
        assertValidPayload(p, samplesLen: 32_000)
    }

    func testLeadingUntimedTextJoinsTheFirstWord() {
        let p = buildPayload(leaves: [leaf("¿Qué tal?", [("Qué", 0.1, 0.3), ("tal", 0.4, 0.6)])], samplesLen: 32_000, languageTag: "es")
        XCTAssertEqual(p.fragments.first?.join, "¿Qué")
        assertValidPayload(p, samplesLen: 32_000)
    }

    func testUnspacedPiecesJoinWithoutSpaces() {
        let p = buildPayload(
            leaves: [leaf("今日は。", [("今", 0.1, 0.2), ("日", 0.2, 0.3), ("は", 0.3, 0.5)])], samplesLen: 32_000, languageTag: "ja")
        XCTAssertEqual(p.fragments.map(\.join), ["今", "日", "は。"])
        assertValidPayload(p, samplesLen: 32_000)
    }

    func testCollapsedOverlappingAndOutOfRangeWordsStayValid() {
        let p = buildPayload(
            leaves: [leaf("a b c d", [("a", 0.10, 0.30), ("b", 0.20, 0.25), ("c", 0.31, 0.31), ("d", 1.9, 5.0)])],
            samplesLen: 32_000, languageTag: "en")
        XCTAssertEqual(p.text, "a b c d")
        XCTAssertEqual(p.fragments.last?.end_sample, 32_000)
        assertValidPayload(p, samplesLen: 32_000)
    }

    func testWordsWithNoLengthKeepTheirText() {
        for words in [[("yes", 0.5, 0.5)], [("yes", 2.0, 2.4), ("sir", 2.4, 2.8)]] {
            let text = words.map { $0.0 }.joined(separator: " ")
            let p = buildPayload(leaves: [leaf(text, words)], samplesLen: 32_000, languageTag: "en")
            XCTAssertEqual(p.precision, "window_only")
            XCTAssertEqual(p.fragments, [DecodedFragment(join: text, start_sample: 0, end_sample: 32_000)])
            assertValidPayload(p, samplesLen: 32_000)
        }
    }

    func testDecomposedModelTextIsNormalized() {
        let decomposed = "Cafe\u{301} ole\u{301}"
        let p = buildPayload(leaves: [leaf(decomposed, [("Cafe\u{301}", 0.1, 0.3), ("olé", 0.4, 0.6)])], samplesLen: 32_000, languageTag: "fr")
        XCTAssertEqual(Array(p.text.unicodeScalars), Array("Café olé".precomposedStringWithCanonicalMapping.unicodeScalars))
        XCTAssertEqual(p.precision, "word_interval")
        assertValidPayload(p, samplesLen: 32_000)
    }

    func testUntimedOrMismatchedWordsFallBackToWindowOnly() {
        for words in [[(String, Double, Double)](), [("\u{FFFD}", 0.1, 0.2)]] {
            let p = buildPayload(leaves: [leaf("real words here", words)], samplesLen: 32_000, languageTag: "en")
            XCTAssertEqual(p.precision, "window_only")
            XCTAssertEqual(p.fragments, [DecodedFragment(join: "real words here", start_sample: 0, end_sample: 32_000)])
            assertValidPayload(p, samplesLen: 32_000)
        }
    }

    func testALeafTheAlignerCouldNotTimeNeverBorrowsANeighboursTime() {
        let timed = leaf("one two", [("one", 0.1, 0.3), ("two", 0.4, 0.6)], length: 16_000)
        let untimed = DecodedLeaf(
            offset: 16_000, length: 16_000, result: WindowResult(text: "three four", words: [], capped: false))
        for leaves in [[timed, untimed], [untimed, timed]] {
            let p = buildPayload(leaves: leaves, samplesLen: 32_000, languageTag: "en")
            XCTAssertEqual(p.precision, "window_only")
            XCTAssertEqual(p.fragments.count, 1)
            assertValidPayload(p, samplesLen: 32_000)
        }
        let skipped = buildPayload(leaves: [leaf("one two three", [("one", 0.1, 0.3), ("three", 0.8, 1.0)])], samplesLen: 32_000, languageTag: "en")
        XCTAssertEqual(skipped.precision, "window_only")
    }

    func testOnlyAWindowEmptiedByBlankingSaysWhy() throws {
        let blank = DecodedLeaf(offset: 0, length: 16_000, result: nil)
        let punctuation = leaf(" . ", [])
        let spoken = leaf("two", [("two", 0.1, 0.3)], offset: 16_000, length: 16_000)
        func payload(_ leaves: [DecodedLeaf]) -> DecodePayload {
            buildPayload(leaves: leaves, samplesLen: 32_000, languageTag: "en")
        }
        XCTAssertEqual(payload([punctuation]), emptyPayload)
        for leaves in [[blank], [blank, punctuation], [punctuation, blank]] {
            XCTAssertEqual(payload(leaves), blankedPayload)
        }
        XCTAssertEqual(payload([blank, spoken]).text, "two")
        XCTAssertNil(payload([blank, spoken]).suppression)
        func json(_ payload: DecodePayload) -> String { String(decoding: encodeJSON(payload), as: UTF8.self) }
        XCTAssertFalse(json(emptyPayload).contains("suppression"))
        XCTAssertTrue(json(blankedPayload).contains(#""suppression":"max_tokens""#))
    }

    func testLeavesJoinWithASpaceAndOffset() {
        let p = buildPayload(
            leaves: [leaf("one", [("one", 0.1, 0.3)], length: 16_000), DecodedLeaf(offset: 16_000, length: 8_000, result: nil),
                     leaf("two", [("two", 0.1, 0.3)], offset: 24_000, length: 8_000)],
            samplesLen: 32_000, languageTag: "en")
        XCTAssertEqual(p.text, "one two")
        XCTAssertEqual(p.fragments.map(\.start_sample), [1_600, 25_600])
        assertValidPayload(p, samplesLen: 32_000)
    }

    func testShortAndSilentWindowsAreUndecodable() {
        XCTAssertTrue(isUndecodable([0.5]))
        XCTAssertTrue(isUndecodable([Float](repeating: 0, count: 320_000)))
        XCTAssertFalse(isUndecodable([Float](repeating: 0.01, count: 16_000)))
    }
}

final class CappedWindowTests: XCTestCase {
    private let clean = WindowResult(text: "fine", words: [TimedWord(word: "fine", start: 0.1, end: 0.3)], capped: false)
    private let capped = WindowResult(text: "M M M", words: [], capped: true)
    private let window = [Float](repeating: 0.01, count: 320_000)

    func testUncappedWindowDecodesOnce() async throws {
        let t = ScriptedTranscriber { _, _ in self.clean }
        let leaves = try await decodeWindow(window, with: t)
        XCTAssertEqual(leaves, [DecodedLeaf(offset: 0, length: 320_000, result: clean)])
        XCTAssertEqual(t.calls.count, 1)
        XCTAssertFalse(t.calls[0].antiLoop)
    }

    func testCappedWindowRetriesWithAntiLoopAndKeepsTheRetry() async throws {
        let t = ScriptedTranscriber { _, antiLoop in antiLoop ? self.clean : self.capped }
        let leaves = try await decodeWindow(window, with: t)
        XCTAssertEqual(leaves.map(\.result), [clean])
        XCTAssertEqual(t.calls.map(\.antiLoop), [false, true])
    }

    func testStillCappedWindowSplitsOnTheTenMsGrid() async throws {
        let t = ScriptedTranscriber { length, _ in length == 320_000 ? self.capped : self.clean }
        let leaves = try await decodeWindow(window, with: t)
        XCTAssertEqual(leaves.count, 2)
        XCTAssertEqual(leaves[0].length % samplesPer10ms, 0)
        XCTAssertEqual(leaves[0].length + leaves[1].length, 320_000)
        XCTAssertTrue(leaves.allSatisfy { $0.result == clean })
    }

    func testRunawayIsBlankedNeverEmittedTruncatedAndBounded() async throws {
        let t = ScriptedTranscriber { _, _ in self.capped }
        let leaves = try await decodeWindow(window, with: t)
        XCTAssertEqual(leaves.count, 4)
        XCTAssertTrue(leaves.allSatisfy { $0.result == nil })
        XCTAssertEqual(t.calls.count, 14)
        XCTAssertEqual(buildPayload(leaves: leaves, samplesLen: 320_000, languageTag: "en"), blankedPayload)
    }

    func testSplitLandsOnTheQuietestFrameInTheMiddleThird() {
        var samples = [Float](repeating: 0.5, count: 48_000)
        for i in 20_000..<20_160 { samples[i] = 0 }
        XCTAssertEqual(quietestSplit(samples, start: 0, end: 48_000), 20_000)
        XCTAssertEqual(quietestSplit(samples, start: 160, end: 48_160) % samplesPer10ms, 0)
    }
}

final class SessionTests: XCTestCase {
    func testOpenDecodeCloseOverFramesAndSilenceSkipsTheModel() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        var members: [CoreMlMember] = []
        for path in pinnedModelPaths {
            let url = root.appendingPathComponent(path)
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data(path.utf8).write(to: url)
            members.append(CoreMlMember(path: path, size_bytes: UInt64(path.utf8.count), sha256: sha256Hex(Data(path.utf8))))
        }
        let open = openRequest(dir: root.path, members: members)
        func pcm(_ samples: [Float]) -> Data {
            var d = Data()
            for v in samples { withUnsafeBytes(of: v.bitPattern.littleEndian) { d.append(contentsOf: $0) } }
            return d
        }
        let speech = pcm([Float](repeating: 0.01, count: 16_000))
        let silence = pcm([Float](repeating: 0, count: 16_000))
        var input = Data()
        input += encodeFrame(Frame(kind: .openRequest, header: encodeJSON(open)))
        for (id, body) in [(UInt64(1), speech), (2, silence)] {
            let req = DecodeRequest(request_id: id, profile_id: open.profile_id, sample_rate: 16_000, samples_len: 16_000, audio_sha256: sha256Hex(body))
            input += encodeFrame(Frame(kind: .decodeRequest, header: encodeJSON(req), body: body))
        }
        input += encodeFrame(Frame(kind: .closeRequest, header: Data("{}".utf8)))

        let t = ScriptedTranscriber { _, _ in WindowResult(text: "hi", words: [TimedWord(word: "hi", start: 0.1, end: 0.2)], capped: false) }
        var source = Bytes(data: input)
        var output = Data()
        let status = await serveSession(input: &source, write: { output.append($0) }, engine: FakeEngine(t), pid: 7)
        XCTAssertEqual(status, 0)
        XCTAssertEqual(t.calls.count, 1, "silence never reaches the model")

        var replies = Bytes(data: output)
        var kinds: [UInt16] = []
        while replies.data.count >= 12 {
            let prefix = [UInt8](try replies.read(12))
            kinds.append(UInt16(prefix[6]) << 8 | UInt16(prefix[7]))
            let h = Int(UInt32(prefix[8]) << 24 | UInt32(prefix[9]) << 16 | UInt32(prefix[10]) << 8 | UInt32(prefix[11]))
            _ = try replies.read(h)
            let l = [UInt8](try replies.read(4))
            _ = try replies.read(Int(UInt32(l[0]) << 24 | UInt32(l[1]) << 16 | UInt32(l[2]) << 8 | UInt32(l[3])))
        }
        XCTAssertEqual(kinds, [2, 4, 4, 6])
    }
}
