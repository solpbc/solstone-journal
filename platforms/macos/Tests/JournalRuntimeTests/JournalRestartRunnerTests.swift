// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Darwin
import Foundation
import JournalRuntimeTestSupport
import Testing
@testable import JournalRuntime

@Suite("JournalRestartRunner")
struct JournalRestartRunnerTests {
    @Test func orphanSweepRunsBeforeStaleStateMoveAside() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        try writeClaim(root: root, pid: 101, startTime: 1_000.0)
        let pidURL = root.appendingPathComponent("health/supervisor.pid")
        let startURL = root.appendingPathComponent("health/supervisor.start_time")
        let terminateRecorder = RestartTerminateRecorder(pidURL: pidURL, startURL: startURL)
        let events = RestartEventRecorder()
        let subprocess = FakeSubprocessRunner()
        subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
        subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
        subprocess.enqueue("service", .success())
        let solstoneBinary = root.appendingPathComponent("bin/solstone")
        let runner = JournalRestartRunner(
            runner: subprocess,
            journalPathProvider: { _ in root.path },
            terminate: { pid, signal in
                terminateRecorder.record(pid: pid, signal: signal)
                return 0
            },
            pidExists: { _ in false },
            evidenceReader: RestartEvidenceReader(evidence: evidence(pid: 101, startTime: 1_000.0)),
            reprobe: { .reachable },
            logSink: { event in
                events.append(event)
            },
            journalBinary: solstoneBinary
        )

        let outcome = await runner.run()

        #expect(outcome == .success)
        #expect(terminateRecorder.snapshot() == [
            .init(pid: 101, signal: SIGTERM, pidFilePresent: true, startFilePresent: true)
        ])
        #expect(!FileManager.default.fileExists(atPath: pidURL.path))
        #expect(FileManager.default.fileExists(atPath: pidURL.path + ".bak"))
        let steps = events.snapshot().map(\.step)
        let sweepIndex = try #require(steps.firstIndex(of: .orphanSweep))
        let moveAsideIndex = try #require(steps.firstIndex(of: .staleStateMoveAside))
        #expect(sweepIndex < moveAsideIndex)
        let serviceInvocation = try #require(subprocess.invocations.first { $0.arguments == ["journal", "service", "restart"] })
        #expect(serviceInvocation.executable == solstoneBinary)
        #expect(serviceInvocation.environment == nil)
    }

    @Test func orphanSweepEscalatesWhenClaimedPIDSurvivesTerm() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        try writeClaim(root: root, pid: 101, startTime: 1_000.0)
        let pidURL = root.appendingPathComponent("health/supervisor.pid")
        let startURL = root.appendingPathComponent("health/supervisor.start_time")
        let terminateRecorder = RestartTerminateRecorder(pidURL: pidURL, startURL: startURL)
        let subprocess = FakeSubprocessRunner()
        subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
        subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
        subprocess.enqueue("service", .success())
        let solstoneBinary = root.appendingPathComponent("bin/solstone")
        let runner = JournalRestartRunner(
            runner: subprocess,
            journalPathProvider: { _ in root.path },
            terminate: { pid, signal in
                terminateRecorder.record(pid: pid, signal: signal)
                return 0
            },
            pidExists: { pid in
                pid == 101 && terminateRecorder.snapshot().contains { $0.signal == SIGTERM }
            },
            evidenceReader: RestartEvidenceReader(evidence: evidence(pid: 101, startTime: 1_000.0)),
            reprobe: { .reachable },
            journalBinary: solstoneBinary
        )

        let outcome = await runner.run()

        #expect(outcome == .success)
        #expect(terminateRecorder.snapshot().map(\.signal) == [SIGTERM, SIGKILL])
        let serviceInvocation = try #require(subprocess.invocations.first { $0.arguments == ["journal", "service", "restart"] })
        #expect(serviceInvocation.executable == solstoneBinary)
        #expect(serviceInvocation.environment == nil)
    }

    @Test func defaultPathProviderRunsJournalConfigShowAndFailsWithoutJournalPath() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let solstoneBinary = root.appendingPathComponent("bin/solstone")
        let subprocess = FakeSubprocessRunner()
        subprocess.enqueue("config", .success(exitCode: 1))
        let runner = JournalRestartRunner(
            runner: subprocess,
            reprobe: { .reachable },
            journalBinary: solstoneBinary
        )

        let outcome = await runner.run()

        guard case .failure(let failure) = outcome else {
            Issue.record("expected failure, got \(outcome)")
            return
        }
        #expect(failure.step == .resolveJournal)
        #expect(failure.diagnostic.commandLabel == "solstone journal config show")
        #expect(subprocess.invocations.count == 1)
        #expect(subprocess.invocations.first?.executable == solstoneBinary)
        #expect(subprocess.invocations.first?.arguments == ["journal", "config", "show"])
        #expect(subprocess.invocations.first?.environment == nil)
    }

    @Test func parseJournalPathHandlesEnglishAndLocalizedConfigShowAndRejectsInvalidLines() {
        let english = """
        path: /Users/owner/My Journal
        source: user config (~/.config/solstone/config.toml)
        wrapper-status: absent
        """
        #expect(parseJournalPath(from: english) == "/Users/owner/My Journal")

        let french = """
        path: /Users/owner/journal
        source: configuration utilisateur (~/.config/solstone/config.toml)
        wrapper-status: unmanaged
        next: déplacez /Users/owner/.local/bin/solstone
        """
        #expect(parseJournalPath(from: french) == "/Users/owner/journal")

        let japanese = """
        path: /Users/owner/日記
        source: ユーザー設定 (~/.config/solstone/config.toml)
        wrapper-status: managed
        """
        #expect(parseJournalPath(from: japanese) == "/Users/owner/日記")

        #expect(parseJournalPath(from: "path: relative/journal\nsource: default\n") == nil)
        #expect(parseJournalPath(from: "path: \nsource: default\n") == nil)
        #expect(parseJournalPath(from: "source: default\nwrapper-status: absent\n") == nil)
        #expect(parseJournalPath(from: "") == nil)
    }

    @Test func defaultPathProviderResolvesReportedFolderAndLeavesDecoyUntouched() async throws {
        let root = try makeTemporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let targetRoot = root.appendingPathComponent("target-journal", isDirectory: true)
        let decoyRoot = root.appendingPathComponent("decoy-journal", isDirectory: true)
        try writeClaim(root: targetRoot, pid: 101, startTime: 1_000.0)
        try writeClaim(root: decoyRoot, pid: 202, startTime: 2_000.0)
        try writeExtraStaleState(root: targetRoot)
        try writeExtraStaleState(root: decoyRoot)

        let targetPidURL = targetRoot.appendingPathComponent("health/supervisor.pid")
        let targetStartURL = targetRoot.appendingPathComponent("health/supervisor.start_time")
        let decoyPidURL = decoyRoot.appendingPathComponent("health/supervisor.pid")
        let decoyReadyURL = decoyRoot.appendingPathComponent("health/supervisor.ready")
        let terminateRecorder = RestartTerminateRecorder(pidURL: targetPidURL, startURL: targetStartURL)
        let events = RestartEventRecorder()

        let configShowOutput = """
        path: \(targetRoot.path)
        source: configuration utilisateur (~/.config/solstone/config.toml)
        wrapper-status: absent
        """
        let subprocess = FakeSubprocessRunner()
        subprocess.enqueue("config", .success(stdout: Data(configShowOutput.utf8), exitCode: 0))
        subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
        subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
        subprocess.enqueue("service", .success())

        let solstoneBinary = root.appendingPathComponent("bin/solstone")
        let runner = JournalRestartRunner(
            runner: subprocess,
            terminate: { pid, signal in
                terminateRecorder.record(pid: pid, signal: signal)
                return 0
            },
            pidExists: { _ in false },
            evidenceReader: MultiRestartEvidenceReader(records: [
                101: evidence(pid: 101, startTime: 1_000.0),
                202: evidence(pid: 202, startTime: 2_000.0),
            ]),
            reprobe: { .reachable },
            logSink: { event in
                events.append(event)
            },
            journalBinary: solstoneBinary
        )

        let outcome = await runner.run()

        #expect(outcome == .success)
        #expect(terminateRecorder.snapshot() == [
            .init(pid: 101, signal: SIGTERM, pidFilePresent: true, startFilePresent: true)
        ])
        #expect(!FileManager.default.fileExists(atPath: targetPidURL.path))
        #expect(FileManager.default.fileExists(atPath: targetPidURL.path + ".bak"))
        #expect(FileManager.default.fileExists(atPath: targetRoot.appendingPathComponent("health/supervisor.ready.bak").path))
        // Decoy folder must remain completely untouched.
        #expect(FileManager.default.fileExists(atPath: decoyPidURL.path))
        #expect(!FileManager.default.fileExists(atPath: decoyPidURL.path + ".bak"))
        #expect(FileManager.default.fileExists(atPath: decoyReadyURL.path))
        #expect(!FileManager.default.fileExists(atPath: decoyReadyURL.path + ".bak"))

        let resolveEvent = try #require(events.snapshot().first { $0.step == .resolveJournal })
        #expect(resolveEvent.outcome == "success")
        #expect(resolveEvent.detail == targetRoot.path)
        let serviceInvocation = try #require(subprocess.invocations.first { $0.arguments == ["journal", "service", "restart"] })
        #expect(serviceInvocation.executable == solstoneBinary)
    }

    @Test func defaultPathProviderHaltsBeforeCleanupOnExit75() async throws {
        for stdoutPayload in [
            "",
            "path: REPLACE_WITH_ROOT\nsource: built-in default (~/journal)\nwrapper-status: absent\n",
        ] {
            let root = try makeTemporaryDirectory()
            defer { try? FileManager.default.removeItem(at: root) }
            let journalRoot = root.appendingPathComponent("populated-journal", isDirectory: true)
            try writeClaim(root: journalRoot, pid: 303, startTime: 3_000.0)
            try writeExtraStaleState(root: journalRoot)

            let pidURL = journalRoot.appendingPathComponent("health/supervisor.pid")
            let startURL = journalRoot.appendingPathComponent("health/supervisor.start_time")
            let readyURL = journalRoot.appendingPathComponent("health/supervisor.ready")
            let terminateRecorder = RestartTerminateRecorder(pidURL: pidURL, startURL: startURL)
            let reprobeCounter = RestartCounter()
            let solstoneBinary = root.appendingPathComponent("bin/solstone")

            let renderedStdout = stdoutPayload.replacingOccurrences(of: "REPLACE_WITH_ROOT", with: journalRoot.path)
            let subprocess = FakeSubprocessRunner()
            subprocess.enqueue(
                "config",
                .success(
                    stdout: Data(renderedStdout.utf8),
                    stderr: Data("solstone: config.toml could not be read as UTF-8\n".utf8),
                    exitCode: 75
                )
            )
            // Enqueue launchctl and service responses so a failure to stop at .resolveJournal
            // would run sweep, move-aside, and service restart instead of stalling on missing queue entries.
            subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
            subprocess.enqueue("print", .success(stderr: Data(restartNotFoundLaunchctlError.utf8), exitCode: 113))
            subprocess.enqueue("service", .success())

            let runner = JournalRestartRunner(
                runner: subprocess,
                terminate: { pid, signal in
                    terminateRecorder.record(pid: pid, signal: signal)
                    return 0
                },
                pidExists: { _ in false },
                evidenceReader: RestartEvidenceReader(evidence: evidence(pid: 303, startTime: 3_000.0)),
                reprobe: {
                    reprobeCounter.increment()
                    return .reachable
                },
                journalBinary: solstoneBinary
            )

            let outcome = await runner.run()

            guard case .failure(let failure) = outcome else {
                Issue.record("expected failure on exit 75, got \(outcome)")
                return
            }
            #expect(failure.step == .resolveJournal)
            #expect(failure.diagnostic.commandLabel == "solstone journal config show")
            #expect(terminateRecorder.snapshot().isEmpty)
            #expect(FileManager.default.fileExists(atPath: pidURL.path))
            #expect(!FileManager.default.fileExists(atPath: pidURL.path + ".bak"))
            #expect(FileManager.default.fileExists(atPath: startURL.path))
            #expect(!FileManager.default.fileExists(atPath: startURL.path + ".bak"))
            #expect(FileManager.default.fileExists(atPath: readyURL.path))
            #expect(!FileManager.default.fileExists(atPath: readyURL.path + ".bak"))
            #expect(subprocess.invocations.count == 1)
            #expect(subprocess.invocations.first?.arguments == ["journal", "config", "show"])
            #expect(reprobeCounter.value() == 0)
        }
    }
}

private func writeExtraStaleState(root: URL) throws {
    let health = root.appendingPathComponent("health", isDirectory: true)
    try FileManager.default.createDirectory(at: health, withIntermediateDirectories: true)
    try Data("ready\n".utf8).write(to: health.appendingPathComponent("supervisor.ready"))
    try Data("5015\n".utf8).write(to: health.appendingPathComponent("convey.port"))
}

private struct MultiRestartEvidenceReader: JournalProcessEvidenceReading {
    let records: [pid_t: JournalProcessEvidence]

    func evidence(for pid: pid_t) async -> JournalProcessEvidence? {
        records[pid]
    }
}

private final class RestartCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0

    func increment() {
        lock.withLock { count += 1 }
    }

    func value() -> Int {
        lock.withLock { count }
    }
}

private let restartNotFoundLaunchctlError = """
Bad request.
Could not find service "org.solpbc.solstone" in domain for user gui: 501

"""

private func writeClaim(root: URL, pid: pid_t, startTime: Double) throws {
    let health = root.appendingPathComponent("health", isDirectory: true)
    try FileManager.default.createDirectory(at: health, withIntermediateDirectories: true)
    try Data("\(pid)\n".utf8)
        .write(to: health.appendingPathComponent("supervisor.pid"))
    try Data("\(startTime)\n".utf8)
        .write(to: health.appendingPathComponent("supervisor.start_time"))
}

private func evidence(pid: pid_t, startTime: Double) -> JournalProcessEvidence {
    JournalProcessEvidence(
        pid: pid,
        ppid: 1,
        uid: getuid(),
        username: currentUsername(),
        kernelStartTime: startTime
    )
}

private func makeTemporaryDirectory() throws -> URL {
    let url = FileManager.default.temporaryDirectory
        .appendingPathComponent("journal-restart-runner-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url
}

private struct RestartTerminateRecord: Equatable {
    let pid: pid_t
    let signal: Int32
    let pidFilePresent: Bool
    let startFilePresent: Bool
}

private final class RestartTerminateRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private let pidURL: URL
    private let startURL: URL
    private var records: [RestartTerminateRecord] = []

    init(pidURL: URL, startURL: URL) {
        self.pidURL = pidURL
        self.startURL = startURL
    }

    func record(pid: pid_t, signal: Int32) {
        lock.withLock {
            records.append(RestartTerminateRecord(
                pid: pid,
                signal: signal,
                pidFilePresent: FileManager.default.fileExists(atPath: pidURL.path),
                startFilePresent: FileManager.default.fileExists(atPath: startURL.path)
            ))
        }
    }

    func snapshot() -> [RestartTerminateRecord] {
        lock.withLock { records }
    }
}

private final class RestartEventRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var events: [JournalRestartLogEvent] = []

    func append(_ event: JournalRestartLogEvent) {
        lock.withLock { events.append(event) }
    }

    func snapshot() -> [JournalRestartLogEvent] {
        lock.withLock { events }
    }
}

private struct RestartEvidenceReader: JournalProcessEvidenceReading {
    let evidence: JournalProcessEvidence

    func evidence(for pid: pid_t) async -> JournalProcessEvidence? {
        evidence.pid == pid ? evidence : nil
    }
}
