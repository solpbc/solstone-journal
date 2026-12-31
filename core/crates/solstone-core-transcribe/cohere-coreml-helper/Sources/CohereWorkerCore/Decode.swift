// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation

/// One aligned word, in seconds from the start of the audio it was decoded from.
public struct TimedWord: Equatable, Sendable {
    public let word: String
    public let start: Double
    public let end: Double

    public init(word: String, start: Double, end: Double) {
        self.word = word
        self.start = start
        self.end = end
    }
}

/// What one model call on one stretch of audio produced.
public struct WindowResult: Equatable, Sendable {
    public let text: String
    public let words: [TimedWord]
    /// The decoder used its whole token budget without finishing: the tail of
    /// the audio is missing from `text` and the word times are stretched.
    public let capped: Bool

    public init(text: String, words: [TimedWord], capped: Bool) {
        self.text = text
        self.words = words
        self.capped = capped
    }
}

/// One model call. `antiLoop` asks for repetition penalty 1.1 and no
/// repeated 3-grams, the settings that break greedy loops.
public protocol WindowTranscriber {
    func transcribe(_ samples: [Float], antiLoop: Bool) async throws -> WindowResult
}

/// A decoded stretch of the window: `result` is `nil` when it stayed capped
/// after every retry and was left blank.
public struct DecodedLeaf: Equatable, Sendable {
    public let offset: Int
    public let length: Int
    public let result: WindowResult?
}

public let samplesPer10ms = 160
/// Windows shorter than this hold too few mel frames to decode (100 ms).
public let minDecodeSamples = 1_600
/// Peak at or below one 16-bit step: digital silence.
public let silencePeak: Float = 1.0 / 32_768

/// Whether a window is too short or too quiet to hold speech. Such a window
/// decodes to an empty payload instead of reaching the model, which would
/// throw on too few mel frames and end the recording.
public func isUndecodable(_ samples: [Float]) -> Bool {
    samples.count < minDecodeSamples || !samples.contains { abs($0) > silencePeak }
}
/// Splits stop at this depth: a 20 s window ends in leaves of at least ~2 s.
public let maxSplitDepth = 2
private let minSplitSamples = 2 * Int(sampleRate)

/// Decode `samples` without ever keeping a capped result: retry a capped
/// stretch with the anti-loop settings, then split it at its quietest 10 ms
/// frame and decode each half the same way. A stretch still capped at
/// `maxSplitDepth` is a runaway and is left blank rather than emitted
/// truncated with stretched word times.
public func decodeWindow(_ samples: [Float], with transcriber: WindowTranscriber) async throws -> [DecodedLeaf] {
    try await decodeRange(samples, start: 0, end: samples.count, depth: 0, transcriber: transcriber)
}

private func decodeRange(
    _ samples: [Float], start: Int, end: Int, depth: Int, transcriber: WindowTranscriber
) async throws -> [DecodedLeaf] {
    let slice = Array(samples[start..<end])
    for antiLoop in [false, true] {
        let result = try await transcriber.transcribe(slice, antiLoop: antiLoop)
        if !result.capped {
            return [DecodedLeaf(offset: start, length: end - start, result: result)]
        }
    }
    guard depth < maxSplitDepth, end - start >= 2 * minSplitSamples else {
        return [DecodedLeaf(offset: start, length: end - start, result: nil)]
    }
    let mid = quietestSplit(samples, start: start, end: end)
    let left = try await decodeRange(samples, start: start, end: mid, depth: depth + 1, transcriber: transcriber)
    let right = try await decodeRange(samples, start: mid, end: end, depth: depth + 1, transcriber: transcriber)
    return left + right
}

/// The 10 ms frame boundary (from `start`) in the middle third of
/// `start..<end` whose following frame has the least energy.
public func quietestSplit(_ samples: [Float], start: Int, end: Int) -> Int {
    let length = end - start
    let firstFrame = (length / 3 + samplesPer10ms - 1) / samplesPer10ms
    let lastFrame = (2 * length / 3) / samplesPer10ms
    var best = start + max(1, length / 2 / samplesPer10ms) * samplesPer10ms
    var bestEnergy = Float.infinity
    if firstFrame <= lastFrame {
        for frame in firstFrame...lastFrame {
            let lo = start + frame * samplesPer10ms
            let hi = min(lo + samplesPer10ms, end)
            guard hi > lo else { continue }
            var energy: Float = 0
            for index in lo..<hi { energy += samples[index] * samples[index] }
            if energy < bestEnergy {
                bestEnergy = energy
                best = lo
            }
        }
    }
    return best
}

/// Unicode `White_Space`, the definition Rust's `str::trim` uses.
private func isWhite(_ scalar: Unicode.Scalar) -> Bool { scalar.properties.isWhitespace }

private func trimmed(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar] {
    var lo = 0
    var hi = scalars.count
    while lo < hi, isWhite(scalars[lo]) { lo += 1 }
    while hi > lo, isWhite(scalars[hi - 1]) { hi -= 1 }
    return Array(scalars[lo..<hi])
}

private func nfcScalars(_ text: String) -> [Unicode.Scalar] {
    Array(text.precomposedStringWithCanonicalMapping.unicodeScalars)
}

private func string(_ scalars: [Unicode.Scalar]) -> String {
    var view = String.UnicodeScalarView()
    view.append(contentsOf: scalars)
    return String(view)
}

/// Languages written without spaces between words; leaves join directly.
public let unspacedLanguageTags: Set<String> = ["ja", "zh"]

/// Turn decoded leaves into a payload the host's `validate_decode_payload`
/// accepts. Normally `word_interval`: the joins concatenate to the text,
/// untimed punctuation rides in the preceding word's join, and every interval
/// is inside the window, non-empty and after the previous one; a word whose
/// interval collapses merges into its neighbour. When the aligner left words
/// untimed or its words don't match the text, the window is reported honestly
/// as `window_only` (one fragment over the whole window) instead of guessing
/// word times or failing the recording. A window left with no text because a
/// stretch was blanked at the token limit says so, so that it can't be taken
/// for silence.
public func buildPayload(leaves: [DecodedLeaf], samplesLen: Int, languageTag: String) -> DecodePayload {
    let payload =
        wordIntervalPayload(leaves: leaves, samplesLen: samplesLen, languageTag: languageTag)
        ?? windowOnlyPayload(leaves: leaves, samplesLen: samplesLen, languageTag: languageTag)
    let blanked = leaves.contains { $0.result == nil }
    return payload.text.isEmpty && blanked ? blankedPayload : payload
}

/// The whole window's text as one `window_only` fragment, or an empty payload.
public func windowOnlyPayload(leaves: [DecodedLeaf], samplesLen: Int, languageTag: String) -> DecodePayload {
    let separator: [Unicode.Scalar] = unspacedLanguageTags.contains(languageTag) ? [] : [" "]
    var joined: [Unicode.Scalar] = []
    for leaf in leaves {
        guard let result = leaf.result else { continue }
        let text = trimmed(nfcScalars(result.text))
        if text.isEmpty { continue }
        if !joined.isEmpty { joined += separator }
        joined += text
    }
    let text = trimmed(nfcScalars(string(joined)))
    guard !text.isEmpty, samplesLen > 0 else { return emptyPayload }
    let value = string(text)
    return DecodePayload(
        precision: "window_only", text: value,
        fragments: [DecodedFragment(join: value, start_sample: 0, end_sample: UInt32(samplesLen))])
}

public let emptyPayload = DecodePayload(precision: "word_interval", text: "", fragments: [])
/// Empty because every retry of some stretch stayed at the token limit.
public let blankedPayload = DecodePayload(
    precision: "word_interval", text: "", fragments: [], suppression: "max_tokens")

private func wordIntervalPayload(leaves: [DecodedLeaf], samplesLen: Int, languageTag: String) -> DecodePayload? {
    let spaced = !unspacedLanguageTags.contains(languageTag)
    var fragments: [(join: [Unicode.Scalar], start: Int, end: Int)] = []
    var carry: [Unicode.Scalar] = []
    var previousLeafHadText = false

    func attach(_ text: [Unicode.Scalar]) {
        if fragments.isEmpty {
            carry += text
        } else {
            fragments[fragments.count - 1].join += text
        }
    }

    for leaf in leaves {
        guard let result = leaf.result else { continue }
        let text = trimmed(nfcScalars(result.text))
        if text.isEmpty { continue }
        if spaced, previousLeafHadText { attach([" "]) }
        previousLeafHadText = true
        var cursor = 0
        for word in result.words {
            let needle = trimmed(nfcScalars(word.word))
            if needle.isEmpty { continue }
            // A word the aligner skipped would ride, untimed, inside its
            // neighbour's interval.
            guard let at = find(needle, in: text, from: cursor), !hasWordCharacters(text[cursor..<at]) else {
                return nil
            }
            let join = carry + Array(text[cursor..<(at + needle.count)])
            carry = []
            cursor = at + needle.count
            let previousEnd = fragments.last?.end ?? 0
            let start = max(previousEnd, clampSample(leaf.offset, word.start, samplesLen))
            let end = clampSample(leaf.offset, word.end, samplesLen)
            if end > start {
                fragments.append((join, start, end))
            } else {
                attach(join)
            }
        }
        // Only punctuation may be left untimed: a leaf whose words the aligner
        // could not time at all (it returns none when alignment fails) falls
        // back to `window_only` rather than borrowing another word's time.
        guard !hasWordCharacters(text[cursor...]) else { return nil }
        attach(Array(text[cursor...]))
    }
    if fragments.isEmpty {
        // Punctuation alone is dropped. Words the aligner gave no length keep their text.
        return hasWordCharacters(carry[...]) ? nil : emptyPayload
    }
    let joined = fragments.flatMap(\.join)
    let text = string(trimmed(joined))
    guard nfcScalars(string(joined)) == joined,
        fragments.allSatisfy({ !trimmed($0.join).isEmpty })
    else {
        return nil
    }
    return DecodePayload(
        precision: "word_interval",
        text: text,
        fragments: fragments.map {
            DecodedFragment(join: string($0.join), start_sample: UInt32($0.start), end_sample: UInt32($0.end))
        })
}

private func hasWordCharacters(_ scalars: ArraySlice<Unicode.Scalar>) -> Bool {
    scalars.contains { $0.properties.isAlphabetic || $0.properties.numericType != nil }
}

private func clampSample(_ offset: Int, _ seconds: Double, _ samplesLen: Int) -> Int {
    guard seconds.isFinite else { return offset }
    let sample = offset + Int((seconds * Double(sampleRate)).rounded())
    return min(max(sample, 0), samplesLen)
}

private func find(_ needle: [Unicode.Scalar], in haystack: [Unicode.Scalar], from: Int) -> Int? {
    guard !needle.isEmpty, haystack.count >= needle.count, from <= haystack.count - needle.count else { return nil }
    for index in from...(haystack.count - needle.count) where haystack[index] == needle[0] {
        if Array(haystack[index..<(index + needle.count)]) == needle { return index }
    }
    return nil
}
