// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import CohereWorkerCore
import CoreML
import Darwin
import FluidAudio
import Foundation

/// Cohere Transcribe 2 Nano on Core ML behind the journal's `SPCH` v1 worker
/// protocol. Launched with no arguments; one session per process.
@main
struct CohereCoreMLHelper {
    static func main() async {
        guard CommandLine.arguments.count == 1 else {
            log("takes no arguments")
            exit(2)
        }
        var input = StandardInput()
        let engine = FluidAudioEngine()
        let status = await serveSession(
            input: &input,
            write: writeStandardOutput,
            engine: engine,
            pid: UInt32(getpid()))
        exit(status)
    }
}

/// Frames are read and written with plain `read`/`write`: `FileHandle`
/// returns autoreleased buffers that the async main never drains, so a long
/// session would keep every decoded window's audio alive.
struct StandardInput: ByteSource {
    mutating func read(_ count: Int) throws -> Data {
        guard count > 0 else { return Data() }
        var buffer = [UInt8](repeating: 0, count: count)
        var filled = 0
        while filled < count {
            let n = buffer.withUnsafeMutableBytes { raw in
                Darwin.read(STDIN_FILENO, raw.baseAddress! + filled, count - filled)
            }
            if n == 0 { break }
            if n < 0 {
                if errno == EINTR { continue }
                throw WorkerError(.internalError, "input read failed", fatal: true)
            }
            filled += n
        }
        return Data(buffer[0..<filled])
    }
}

func writeStandardOutput(_ data: Data) throws {
    try data.withUnsafeBytes { (raw: UnsafeRawBufferPointer) in
        var sent = 0
        while sent < raw.count {
            let n = Darwin.write(STDOUT_FILENO, raw.baseAddress! + sent, raw.count - sent)
            if n < 0 {
                if errno == EINTR { continue }
                throw WorkerError(.internalError, "output write failed", fatal: true)
            }
            sent += n
        }
    }
}

final class FluidAudioEngine: HelperEngine {
    private let pipeline = CoherePipeline()
    private var models: CoherePipeline.LoadedModels?
    private var language: CohereAsrConfig.Language = .english

    var transcriber: WindowTranscriber { FluidAudioTranscriber(engine: self) }

    func load(directory: URL, languageTag: String) async throws -> LoadedModelFacts {
        guard let language = CohereAsrConfig.Language(rawValue: languageTag) else {
            throw WorkerError(.badRequest, "unsupported Cohere language_tag")
        }
        // Only `loadModels` is called: FluidAudio's download and repair paths
        // are never reached. Every choice is explicit so nothing falls back.
        let loaded = try await CoherePipeline.loadModels(
            encoderDir: directory,
            decoderDir: directory,
            vocabDir: directory,
            model: .transcribe2Nano,
            decoderVariant: .v5Int8,
            encoderComputeUnits: .cpuAndNeuralEngine,
            decoderComputeUnits: .cpuAndNeuralEngine,
            wordTimestamps: true,
            // The alignment head on the GPU holds a ~100-320 MiB buffer pool
            // for no accuracy gain; on the CPU it is also faster.
            alignmentComputeUnits: .cpuOnly)
        guard loaded.decoderVariant == .v5Int8, loaded.crossKV != nil, let alignment = loaded.alignment,
            alignment.computeUnits == .cpuOnly, loaded.cacheLength > 0
        else {
            throw WorkerError(.modelLoadFailed, "the speech model loaded without its pinned parts")
        }
        models = loaded
        self.language = language
        return LoadedModelFacts(
            encoderComputeUnits: wireName(loaded.encoderComputeUnits),
            decoderComputeUnits: wireName(loaded.decoderComputeUnits),
            alignmentComputeUnits: wireName(alignment.computeUnits),
            cacheLength: UInt32(loaded.cacheLength))
    }

    func transcribe(_ samples: [Float], antiLoop: Bool) async throws -> WindowResult {
        guard let models else { throw WorkerError(.notReady, "model not loaded") }
        // One window per call, never `transcribeLong`: its sliding splicer
        // breaks word-time monotonicity at seams.
        let result = try await pipeline.transcribe(
            audio: samples,
            models: models,
            language: language,
            transcriptMode: .verbatim,
            repetitionPenalty: antiLoop ? 1.1 : nil,
            noRepeatNgram: antiLoop ? 3 : nil)
        return WindowResult(
            text: result.text,
            words: (result.wordTimings ?? []).map { TimedWord(word: $0.word, start: $0.startTime, end: $0.endTime) },
            capped: result.cappedWindows > 0)
    }
}

struct FluidAudioTranscriber: WindowTranscriber {
    let engine: FluidAudioEngine

    func transcribe(_ samples: [Float], antiLoop: Bool) async throws -> WindowResult {
        try await engine.transcribe(samples, antiLoop: antiLoop)
    }
}

private func wireName(_ units: MLComputeUnits) -> String {
    switch units {
    case .cpuOnly: return "cpu_only"
    case .cpuAndGPU: return "cpu_and_gpu"
    case .cpuAndNeuralEngine: return "cpu_and_neural_engine"
    case .all: return "all"
    @unknown default: return "unknown"
    }
}
