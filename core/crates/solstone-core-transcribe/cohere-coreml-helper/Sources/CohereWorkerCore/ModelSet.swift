// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import CryptoKit
import Foundation

/// The 22 files of Cohere Transcribe 2 Nano's `v5int8` Core ML set with word
/// timestamps: the v3 encoder, the INT8 cache-external decoder, the
/// cross-attention K/V model, the alignment head and the two tokenizers. The
/// helper loads exactly this set, so FluidAudio can never fall back to an
/// older decoder or drop the word timestamps.
public let pinnedModelPaths: [String] = {
    var paths = ["alignment_tokenizer.json", "vocab.json"]
    for model in [
        "cohere_alignment_head", "cohere_cross_kv", "cohere_decoder_cache_external_v5_int8", "cohere_encoder_v3",
    ] {
        for file in ["analytics/coremldata.bin", "coremldata.bin", "metadata.json", "model.mil", "weights/weight.bin"] {
            paths.append("\(model).mlmodelc/\(file)")
        }
    }
    return paths.sorted()
}()

/// Check every member on disk before Core ML sees it: each path component
/// under `directory` is a real directory, each member a regular file (never a
/// symlink) with the expected size and SHA-256. Reads only; never creates,
/// repairs or deletes anything. Returns the verified digests.
public func verifyModelFiles(directory: URL, members: [CoreMlMember]) throws -> [CoreMlMember] {
    let failure = WorkerError(.verificationFailed, "model file verification failed")
    let fm = FileManager.default
    var isDirectory: ObjCBool = false
    guard fm.fileExists(atPath: directory.path, isDirectory: &isDirectory), isDirectory.boolValue else {
        throw failure
    }
    var verified: [CoreMlMember] = []
    for member in members {
        guard isSafeRelativeMemberPath(member.path) else { throw failure }
        let segments = member.path.split(separator: "/").map(String.init)
        var url = directory
        for (index, segment) in segments.enumerated() {
            url.appendPathComponent(segment)
            guard let type = (try? fm.attributesOfItem(atPath: url.path))?[.type] as? FileAttributeType else {
                throw failure
            }
            let isLast = index == segments.count - 1
            guard type == (isLast ? .typeRegular : .typeDirectory) else { throw failure }
        }
        guard let size = (try? fm.attributesOfItem(atPath: url.path))?[.size] as? NSNumber,
            size.uint64Value == member.size_bytes
        else {
            throw failure
        }
        let digest = try sha256OfFile(url, failure: failure)
        guard digest == member.sha256 else { throw failure }
        verified.append(CoreMlMember(path: member.path, size_bytes: member.size_bytes, sha256: digest))
    }
    return verified
}

private func sha256OfFile(_ url: URL, failure: WorkerError) throws -> String {
    guard let handle = try? FileHandle(forReadingFrom: url) else { throw failure }
    defer { try? handle.close() }
    var hasher = SHA256()
    // Each chunk is an autoreleased buffer: drain it per chunk, or hashing
    // the 510 MB set holds all of it until the process exits.
    var done = false
    while !done {
        try autoreleasepool {
            let chunk: Data?
            do {
                chunk = try handle.read(upToCount: 1 << 20)
            } catch {
                throw failure
            }
            guard let chunk, !chunk.isEmpty else {
                done = true
                return
            }
            hasher.update(data: chunk)
        }
    }
    return hasher.finalize().map { String(format: "%02x", $0) }.joined()
}
