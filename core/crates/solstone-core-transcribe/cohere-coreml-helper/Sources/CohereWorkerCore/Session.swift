// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation

/// What the loaded model reports in `Ready`.
public struct LoadedModelFacts: Equatable, Sendable {
    public let encoderComputeUnits: String
    public let decoderComputeUnits: String
    public let alignmentComputeUnits: String
    public let cacheLength: UInt32

    public init(encoderComputeUnits: String, decoderComputeUnits: String, alignmentComputeUnits: String, cacheLength: UInt32) {
        self.encoderComputeUnits = encoderComputeUnits
        self.decoderComputeUnits = decoderComputeUnits
        self.alignmentComputeUnits = alignmentComputeUnits
        self.cacheLength = cacheLength
    }
}

/// The model runtime behind the protocol loop.
public protocol HelperEngine: AnyObject {
    /// Load the already-verified files in `directory`, refusing anything but
    /// the pinned decoder with `cpu_only` word alignment attached.
    func load(directory: URL, languageTag: String) async throws -> LoadedModelFacts
    var transcriber: WindowTranscriber { get }
}

public let helperVersion = "1.1.0"

/// Counts model calls so the helper can report that a capped window was retried.
final class CountingTranscriber: WindowTranscriber {
    private let inner: WindowTranscriber
    private(set) var calls = 0

    init(_ inner: WindowTranscriber) { self.inner = inner }

    func transcribe(_ samples: [Float], antiLoop: Bool) async throws -> WindowResult {
        calls += 1
        return try await inner.transcribe(samples, antiLoop: antiLoop)
    }
}

/// One content-free diagnostic line on stderr.
public func log(_ line: String) {
    FileHandle.standardError.write(Data("cohere-coreml-helper: \(line)\n".utf8))
}
public let fluidAudioVersion = "0.18.8"

/// Serve one `SPCH` v1 session: `Open → Ready`, any number of
/// `Decode → DecodeResponse`, `Close → CloseAck`. Returns the exit status.
public func serveSession<S: ByteSource>(
    input: inout S, write: (Data) throws -> Void, engine: HelperEngine, pid: UInt32
) async -> Int32 {
    var open: OpenRequest?

    func reply(_ kind: MessageKind, _ header: Data, _ body: Data = Data()) -> Bool {
        (try? write(encodeFrame(Frame(kind: kind, header: header, body: body)))) != nil
    }
    func fail(_ requestId: UInt64?, _ error: WorkerError) -> Bool {
        reply(.errorResponse, encodeJSON(ErrorResponse(requestId: requestId, error: error)))
    }

    while true {
        let frame: Frame
        do {
            guard let next = try readRequestFrame(&input, openWindow: open?.max_window_samples) else { return 0 }
            frame = next
        } catch let error as WorkerError {
            _ = fail(nil, error)
            return 1
        } catch {
            _ = fail(nil, WorkerError(.internalError, "input read failed", fatal: true))
            return 1
        }

        switch frame.kind {
        case .openRequest:
            do {
                let request = try decodeOpenRequest(frame.header)
                try validateOpenRequest(request)
                let directory = URL(fileURLWithPath: request.model_dir, isDirectory: true)
                let digests = try verifyModelFiles(directory: directory, members: request.members)
                let facts: LoadedModelFacts
                do {
                    facts = try await engine.load(directory: directory, languageTag: request.language_tag)
                } catch let error as WorkerError {
                    throw error
                } catch {
                    throw WorkerError(.modelLoadFailed, "the speech model could not be loaded")
                }
                let ready = ReadyResponse(
                    open: request, workerVersion: helperVersion, fluidaudioVersion: fluidAudioVersion,
                    encoderComputeUnits: facts.encoderComputeUnits, decoderComputeUnits: facts.decoderComputeUnits,
                    alignmentComputeUnits: facts.alignmentComputeUnits, cacheLength: facts.cacheLength,
                    memberDigests: digests, pid: pid)
                guard reply(.readyResponse, encodeJSON(ready)) else { return 1 }
                open = request
            } catch let error as WorkerError {
                _ = fail(nil, error)
                return 1
            } catch {
                _ = fail(nil, WorkerError(.internalError, "open failed"))
                return 1
            }
        case .decodeRequest:
            guard let session = open else { return 1 }
            var requestId: UInt64?
            do {
                let request = try decodeDecodeRequest(frame.header)
                requestId = request.request_id
                let samples = try validateDecode(request, body: frame.body, open: session)
                let started = DispatchTime.now().uptimeNanoseconds
                let payload: DecodePayload
                if isUndecodable(samples) {
                    payload = emptyPayload
                } else {
                    let leaves: [DecodedLeaf]
                    let counter = CountingTranscriber(engine.transcriber)
                    do {
                        leaves = try await decodeWindow(samples, with: counter)
                        if counter.calls > 1 {
                            // Numbers only: which recovery ran, never what was said.
                            let blanked = leaves.filter { $0.result == nil }.count
                            log("decode recovery: calls=\(counter.calls) leaves=\(leaves.count) blanked=\(blanked)")
                        }
                    } catch let error as WorkerError {
                        throw error
                    } catch {
                        throw WorkerError(.inferenceFailed, "speech decode failed")
                    }
                    payload = buildPayload(leaves: leaves, samplesLen: samples.count, languageTag: session.language_tag)
                }
                let body = encodeJSON(payload)
                guard body.count <= defaultMaxOutputBytes else {
                    throw WorkerError(.outputTooLarge, "decode output too large")
                }
                let elapsed = (DispatchTime.now().uptimeNanoseconds - started) / 1_000_000
                guard reply(.decodeResponse, encodeJSON(DecodeResponseHeader(request: request, elapsedMs: elapsed)), body)
                else { return 1 }
            } catch let error as WorkerError {
                guard fail(requestId, error) else { return 1 }
            } catch {
                guard fail(requestId, WorkerError(.internalError, "decode failed")) else { return 1 }
            }
        case .closeRequest:
            return reply(.closeAck, encodeJSON(EmptyHeader())) ? 0 : 1
        default:
            return 1
        }
    }
}
