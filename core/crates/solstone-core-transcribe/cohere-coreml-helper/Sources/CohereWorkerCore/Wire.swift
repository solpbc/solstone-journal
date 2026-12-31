// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import CryptoKit
import Foundation

// `SPCH` v1 framing and the Core ML open/ready, decode and close headers.
// The journal's `solstone-core-speech-wire` crate is the authority for every
// type here; field names and enum spellings match it exactly.

public let protocolMagic: [UInt8] = Array("SPCH".utf8)
public let protocolVersion: UInt16 = 1
public let sampleRate: UInt32 = 16_000
public let maxHeaderBytes = 16 * 1024
public let maxRequestBodyBytes = 20 * 1024 * 1024
public let defaultMaxOutputBytes = 4 * 1024 * 1024
/// Longest window a decode may carry: 20 s.
public let maxWindowSamplesCeiling: UInt32 = 20 * sampleRate
public let cohereLanguageTags: Set<String> = [
    "ar", "de", "el", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt", "vi", "zh",
]

public enum MessageKind: UInt16, Sendable {
    case openRequest = 1
    case readyResponse = 2
    case decodeRequest = 3
    case decodeResponse = 4
    case closeRequest = 5
    case closeAck = 6
    case errorResponse = 255
}

public enum ErrorCode: String, Codable, Sendable {
    case badRequest = "bad_request"
    case notReady = "not_ready"
    case alreadyOpen = "already_open"
    case tooLarge = "too_large"
    case audioTooLong = "audio_too_long"
    case outputTooLarge = "output_too_large"
    case verificationFailed = "verification_failed"
    case runtimeLoadFailed = "runtime_load_failed"
    case modelLoadFailed = "model_load_failed"
    case inferenceFailed = "inference_failed"
    case invalidOutput = "invalid_output"
    case internalError = "internal_error"
}

/// A protocol failure the helper reports as an `ErrorResponse`. `message` is a
/// fixed string: it never carries a path, transcript or library error text.
public struct WorkerError: Error, Equatable, Sendable {
    public let code: ErrorCode
    public let message: String
    /// The input stream is no longer on a frame boundary; stop after replying.
    public let fatal: Bool

    public init(_ code: ErrorCode, _ message: String, fatal: Bool = false) {
        self.code = code
        self.message = message
        self.fatal = fatal
    }
}

public struct Frame: Equatable, Sendable {
    public let kind: MessageKind
    public let header: Data
    public let body: Data

    public init(kind: MessageKind, header: Data, body: Data = Data()) {
        self.kind = kind
        self.header = header
        self.body = body
    }
}

/// Reads exactly `count` bytes, returning fewer only at end of input.
public protocol ByteSource {
    mutating func read(_ count: Int) throws -> Data
}

/// Reads the next request frame, applying the same caps and session-state
/// checks as the crate's `read_worker_request_frame`: an oversize body is
/// refused before it is read. `openWindow` is `nil` until a session is open.
/// Returns `nil` at a clean end of input between frames.
public func readRequestFrame<S: ByteSource>(_ source: inout S, openWindow: UInt32?) throws -> Frame? {
    let prefix = try source.read(12)
    if prefix.isEmpty { return nil }
    guard prefix.count == 12 else { throw WorkerError(.badRequest, "truncated frame", fatal: true) }
    let bytes = [UInt8](prefix)
    guard Array(bytes[0..<4]) == protocolMagic else {
        throw WorkerError(.badRequest, "invalid speech protocol magic", fatal: true)
    }
    guard be16(bytes, 4) == protocolVersion else {
        throw WorkerError(.badRequest, "unsupported speech protocol version", fatal: true)
    }
    guard let kind = MessageKind(rawValue: be16(bytes, 6)) else {
        throw WorkerError(.badRequest, "unknown speech message kind", fatal: true)
    }
    let headerLength = Int(be32(bytes, 8))
    guard headerLength >= 1, headerLength <= maxHeaderBytes else {
        throw WorkerError(.tooLarge, "frame header too large", fatal: true)
    }
    let header = try source.read(headerLength)
    guard header.count == headerLength else { throw WorkerError(.badRequest, "truncated frame", fatal: true) }
    let lengthBytes = try source.read(4)
    guard lengthBytes.count == 4 else { throw WorkerError(.badRequest, "truncated frame", fatal: true) }
    let bodyLength = Int(be32([UInt8](lengthBytes), 0))
    if bodyLength > maxRequestBodyBytes {
        throw WorkerError(.tooLarge, "frame body too large", fatal: true)
    }
    switch kind {
    case .openRequest:
        if openWindow != nil { throw WorkerError(.alreadyOpen, "session already open", fatal: true) }
        if bodyLength > 0 { throw WorkerError(.tooLarge, "frame body too large", fatal: true) }
    case .decodeRequest:
        guard let window = openWindow else {
            throw WorkerError(.notReady, "decode received before Open/Ready", fatal: true)
        }
        if bodyLength > min(Int(window) * 4, maxRequestBodyBytes) {
            throw WorkerError(.tooLarge, "frame body too large", fatal: true)
        }
    case .closeRequest:
        if bodyLength > 0 { throw WorkerError(.tooLarge, "frame body too large", fatal: true) }
    default:
        throw WorkerError(.badRequest, "unexpected request frame kind", fatal: true)
    }
    let body = try source.read(bodyLength)
    guard body.count == bodyLength else { throw WorkerError(.badRequest, "truncated frame", fatal: true) }
    return Frame(kind: kind, header: header, body: body)
}

public func encodeFrame(_ frame: Frame) -> Data {
    var out = Data(protocolMagic)
    appendBE16(&out, protocolVersion)
    appendBE16(&out, frame.kind.rawValue)
    appendBE32(&out, UInt32(frame.header.count))
    out.append(frame.header)
    appendBE32(&out, UInt32(frame.body.count))
    out.append(frame.body)
    return out
}

private func be16(_ bytes: [UInt8], _ at: Int) -> UInt16 {
    UInt16(bytes[at]) << 8 | UInt16(bytes[at + 1])
}

private func be32(_ bytes: [UInt8], _ at: Int) -> UInt32 {
    UInt32(bytes[at]) << 24 | UInt32(bytes[at + 1]) << 16 | UInt32(bytes[at + 2]) << 8 | UInt32(bytes[at + 3])
}

private func appendBE16(_ data: inout Data, _ value: UInt16) {
    data.append(contentsOf: [UInt8(value >> 8), UInt8(value & 0xff)])
}

private func appendBE32(_ data: inout Data, _ value: UInt32) {
    data.append(contentsOf: [UInt8(value >> 24), UInt8((value >> 16) & 0xff), UInt8((value >> 8) & 0xff), UInt8(value & 0xff)])
}

// MARK: - Headers

public struct CoreMlMember: Codable, Equatable, Hashable, Sendable {
    public let path: String
    public let size_bytes: UInt64
    public let sha256: String

    public init(path: String, size_bytes: UInt64, sha256: String) {
        self.path = path
        self.size_bytes = size_bytes
        self.sha256 = sha256
    }

    static let keys: Set<String> = ["path", "size_bytes", "sha256"]
}

public struct OpenRequest: Codable, Equatable, Sendable {
    public let protocol_version: UInt16
    public let adapter: String
    public let profile_id: String
    public let model_dir: String
    public let model_revision: String
    public let decoder_variant: String
    public let members: [CoreMlMember]
    public let sample_rate: UInt32
    public let max_window_samples: UInt32
    public let language_tag: String

    static let keys: Set<String> = [
        "protocol_version", "adapter", "profile_id", "model_dir", "model_revision", "decoder_variant",
        "members", "sample_rate", "max_window_samples", "language_tag",
    ]
}

public struct ReadyResponse: Codable, Equatable, Sendable {
    public let protocol_version: UInt16
    public let adapter: String
    public let profile_id: String
    public let model_revision: String
    public let decoder_variant: String
    public let worker_version: String
    public let fluidaudio_version: String
    public let provider: String
    public let encoder_compute_units: String
    public let decoder_compute_units: String
    public let alignment_compute_units: String
    public let cache_length: UInt32
    public let language_tag: String
    public let sample_rate: UInt32
    public let max_window_samples: UInt32
    public let max_output_bytes: UInt32
    public let member_digests: [CoreMlMember]
    public let pid: UInt32

    public init(
        open: OpenRequest, workerVersion: String, fluidaudioVersion: String, encoderComputeUnits: String,
        decoderComputeUnits: String, alignmentComputeUnits: String, cacheLength: UInt32,
        memberDigests: [CoreMlMember], pid: UInt32
    ) {
        protocol_version = protocolVersion
        adapter = open.adapter
        profile_id = open.profile_id
        model_revision = open.model_revision
        decoder_variant = open.decoder_variant
        worker_version = workerVersion
        fluidaudio_version = fluidaudioVersion
        provider = "coreml"
        encoder_compute_units = encoderComputeUnits
        decoder_compute_units = decoderComputeUnits
        alignment_compute_units = alignmentComputeUnits
        cache_length = cacheLength
        language_tag = open.language_tag
        sample_rate = open.sample_rate
        max_window_samples = open.max_window_samples
        max_output_bytes = UInt32(defaultMaxOutputBytes)
        member_digests = memberDigests
        self.pid = pid
    }
}

public struct DecodeRequest: Codable, Equatable, Sendable {
    public let request_id: UInt64
    public let profile_id: String
    public let sample_rate: UInt32
    public let samples_len: UInt32
    public let audio_sha256: String

    static let keys: Set<String> = ["request_id", "profile_id", "sample_rate", "samples_len", "audio_sha256"]
}

public struct DecodeResponseHeader: Codable, Equatable, Sendable {
    public let request_id: UInt64
    public let profile_id: String
    public let audio_sha256: String
    public let samples_len: UInt32
    public let elapsed_ms: UInt64

    public init(request: DecodeRequest, elapsedMs: UInt64) {
        request_id = request.request_id
        profile_id = request.profile_id
        audio_sha256 = request.audio_sha256
        samples_len = request.samples_len
        elapsed_ms = elapsedMs
    }
}

public struct DecodedFragment: Codable, Equatable, Sendable {
    public var join: String
    public var start_sample: UInt32
    public var end_sample: UInt32
}

public struct DecodePayload: Codable, Equatable, Sendable {
    public let precision: String
    public let text: String
    public let fragments: [DecodedFragment]
    /// Why an empty payload is empty on purpose; left out of the JSON otherwise.
    public let suppression: String?

    public init(precision: String, text: String, fragments: [DecodedFragment], suppression: String? = nil) {
        self.precision = precision
        self.text = text
        self.fragments = fragments
        self.suppression = suppression
    }
}

public struct ErrorResponse: Codable, Equatable, Sendable {
    public let request_id: UInt64?
    public let code: ErrorCode
    public let retryable: Bool
    public let message: String

    public init(requestId: UInt64?, error: WorkerError) {
        request_id = requestId
        code = error.code
        retryable = false
        message = error.message
    }
}

public struct EmptyHeader: Codable, Equatable, Sendable {
    public init() {}
}

// MARK: - Strict JSON

/// Decode a header, refusing any field the journal's type does not have: a
/// field the helper silently ignored could be a guard the host thinks is on.
public func decodeStrict<T: Decodable>(_ type: T.Type, from data: Data, keys: Set<String>) throws -> T {
    guard let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
        Set(object.keys).isSubset(of: keys)
    else {
        throw WorkerError(.badRequest, "invalid request header")
    }
    if type == OpenRequest.self {
        guard let members = object["members"] as? [[String: Any]],
            members.allSatisfy({ Set($0.keys).isSubset(of: CoreMlMember.keys) })
        else {
            throw WorkerError(.badRequest, "invalid request header")
        }
    }
    do {
        return try JSONDecoder().decode(type, from: data)
    } catch {
        throw WorkerError(.badRequest, "invalid request header")
    }
}

public func decodeOpenRequest(_ data: Data) throws -> OpenRequest {
    try decodeStrict(OpenRequest.self, from: data, keys: OpenRequest.keys)
}

public func decodeDecodeRequest(_ data: Data) throws -> DecodeRequest {
    try decodeStrict(DecodeRequest.self, from: data, keys: DecodeRequest.keys)
}

public func encodeJSON<T: Encodable>(_ value: T) -> Data {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.withoutEscapingSlashes, .sortedKeys]
    // Every type here encodes; a failure would be a programming error.
    return (try? encoder.encode(value)) ?? Data("{}".utf8)
}

// MARK: - Request checks

public func isSafePlainFilename(_ name: String) -> Bool {
    let bytes = Array(name.utf8)
    guard !bytes.isEmpty, bytes.count <= 255, name != ".", name != ".." else { return false }
    if name.hasPrefix(".") || name.hasSuffix(".") || name.hasSuffix(" ") || name.contains("..") {
        return false
    }
    return !bytes.contains { $0 == UInt8(ascii: "/") || $0 == UInt8(ascii: "\\") || $0 == 0 || $0 == UInt8(ascii: ":") || $0 < 0x20 || $0 == 0x7f }
}

public func isSafeRelativeMemberPath(_ path: String) -> Bool {
    guard !path.isEmpty, path.utf8.count <= 1024 else { return false }
    let segments = path.split(separator: "/", omittingEmptySubsequences: false)
    return segments.count <= 4 && segments.allSatisfy { isSafePlainFilename(String($0)) }
}

public func isSha256Hex(_ value: String) -> Bool {
    value.utf8.count == 64 && value.utf8.allSatisfy { (0x30...0x39).contains($0) || (0x61...0x66).contains($0) }
}

/// The open request's own invariants, as `validate_coreml_open_request`
/// checks them on the host, plus the helper's pinned model set.
public func validateOpenRequest(_ open: OpenRequest) throws {
    guard open.protocol_version == protocolVersion else {
        throw WorkerError(.badRequest, "unsupported protocol_version")
    }
    guard open.adapter == "fluidaudio-cohere-v1" else { throw WorkerError(.badRequest, "unsupported adapter") }
    guard open.decoder_variant == "v5int8" else { throw WorkerError(.badRequest, "unsupported decoder_variant") }
    guard !open.profile_id.isEmpty, open.profile_id.utf8.count <= 128,
        open.profile_id.utf8.allSatisfy({ isProfileIdByte($0) })
    else {
        throw WorkerError(.badRequest, "invalid profile_id")
    }
    guard open.model_dir.hasPrefix("/"), !open.model_dir.contains("\0") else {
        throw WorkerError(.badRequest, "invalid model_dir")
    }
    guard open.model_revision.utf8.count == 40,
        open.model_revision.utf8.allSatisfy({ (0x30...0x39).contains($0) || (0x61...0x66).contains($0) })
    else {
        throw WorkerError(.badRequest, "invalid model_revision")
    }
    guard open.sample_rate == sampleRate else { throw WorkerError(.badRequest, "sample_rate must be 16000") }
    guard open.max_window_samples >= 1, open.max_window_samples <= maxWindowSamplesCeiling else {
        throw WorkerError(.badRequest, "max_window_samples outside 1..=20 s")
    }
    guard cohereLanguageTags.contains(open.language_tag) else {
        throw WorkerError(.badRequest, "unsupported Cohere language_tag")
    }
    for member in open.members {
        guard isSafeRelativeMemberPath(member.path), member.size_bytes > 0, isSha256Hex(member.sha256) else {
            throw WorkerError(.badRequest, "invalid member")
        }
    }
    guard Set(open.members.map(\.path)) == Set(pinnedModelPaths), open.members.count == pinnedModelPaths.count else {
        throw WorkerError(.verificationFailed, "model set is not the pinned v5int8 set")
    }
}

/// Validate a decode header and body and return the samples. Mirrors the
/// host's PCM encoding: little-endian `f32`, finite, digest over the bytes.
public func validateDecode(_ request: DecodeRequest, body: Data, open: OpenRequest) throws -> [Float] {
    guard request.profile_id == open.profile_id else { throw WorkerError(.badRequest, "profile_id mismatch") }
    guard request.sample_rate == sampleRate else { throw WorkerError(.badRequest, "sample_rate must be 16000") }
    guard request.samples_len > 0 else { throw WorkerError(.badRequest, "audio payload must contain at least one sample") }
    guard request.samples_len <= open.max_window_samples else { throw WorkerError(.audioTooLong, "audio window too long") }
    guard body.count == Int(request.samples_len) * 4 else { throw WorkerError(.badRequest, "body length mismatch") }
    guard sha256Hex(body) == request.audio_sha256 else { throw WorkerError(.badRequest, "audio digest mismatch") }
    var samples = [Float](repeating: 0, count: Int(request.samples_len))
    let bytes = [UInt8](body)
    for index in 0..<samples.count {
        let at = index * 4
        let bits = UInt32(bytes[at]) | UInt32(bytes[at + 1]) << 8 | UInt32(bytes[at + 2]) << 16 | UInt32(bytes[at + 3]) << 24
        let value = Float(bitPattern: bits)
        guard value.isFinite else { throw WorkerError(.badRequest, "non-finite sample") }
        samples[index] = value
    }
    return samples
}

private func isProfileIdByte(_ byte: UInt8) -> Bool {
    (0x30...0x39).contains(byte) || (0x41...0x5a).contains(byte) || (0x61...0x7a).contains(byte)
        || byte == UInt8(ascii: "-") || byte == UInt8(ascii: "_") || byte == UInt8(ascii: ".")
}

public func sha256Hex(_ data: Data) -> String {
    SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
}
