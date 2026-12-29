// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Darwin
import Foundation
import JournalRuntimeTestSupport
import Testing
@testable import JournalRuntime

@Suite("JournalHealthCheck")
struct JournalHealthCheckTests {
    private let journalBinary = FileManager.default.temporaryDirectory
        .appendingPathComponent("journal-health-check-tests-\(UUID().uuidString)", isDirectory: true)
        .appendingPathComponent("bin/solstone")

    @Test func restartingStatusCarriesOptionalRunnerGenerationWithoutDiagnostic() {
        let manual = JournalRuntimeStatus.restarting(generation: nil)
        let automatic = JournalRuntimeStatus.restarting(generation: 7)

        #expect(manual.isRestarting)
        #expect(automatic.isRestarting)
        #expect(manual.diagnostic == nil)
        #expect(automatic.diagnostic == nil)
    }

    @Test func runUsesJournalHealthOnly() async {
        let runner = FakeSubprocessRunner()
        runner.enqueue("health", .success(stdout: Data("ok\n".utf8)))

        let result = await JournalHealthCheck.run(journalBinary: journalBinary, runner: runner)

        #expect(result == .healthy)
        #expect(runner.invocations.map(\.executable) == [journalBinary])
        #expect(runner.invocations.first?.arguments == ["journal", "health"])
    }

    @Test func runNonzeroReturnsStoppedDiagnostic() async {
        let runner = FakeSubprocessRunner()
        runner.enqueue("health", .success(stderr: Data("/Users/jr/journal failed\n".utf8), exitCode: 1))

        let result = await JournalHealthCheck.run(journalBinary: journalBinary, runner: runner)

        guard case .stopped(let diagnostic) = result else {
            Issue.record("expected stopped, got \(result)")
            return
        }
        #expect(diagnostic.commandLabel == "solstone journal health")
        #expect(diagnostic.exitCode == 1)
        #expect(diagnostic.outputExcerpt?.contains("journal failed") == true)
        #expect(runner.invocations.map(\.executable) == [journalBinary])
    }

    @Test func versionRunsJournalVersionWithDefaultTimeout() async {
        let runner = FakeSubprocessRunner()
        runner.enqueue("--version", .success(stdout: Data("solstone 1.2.3\n".utf8)))

        let version = await JournalHealthCheck.version(journalBinary: journalBinary, runner: runner)

        #expect(version == "1.2.3")
        #expect(runner.invocations == [
            .init(executable: journalBinary, arguments: ["journal", "--version"], timeout: .seconds(5))
        ])
    }

    @Test func versionTimeoutReturnsNil() async {
        let timeout: Duration = .milliseconds(20)
        let runner = FakeSubprocessRunner()
        runner.enqueue("--version", .success(delay: timeout))

        let version = await JournalHealthCheck.version(journalBinary: journalBinary, runner: runner, timeout: timeout)

        #expect(version == nil)
        #expect(runner.invocations.first?.timeout == timeout)
    }

    @Test func diagnosticSanitizerCollapsesWhitespaceStripsHomeAndCaps() {
        let long = "/Users/jr/path\n\t" + String(repeating: "x", count: 250)

        let sanitized = sanitizeJournalDiagnosticOutput(long, homeDirectory: "/Users/jr", limit: 40)

        #expect(sanitized == "~/path \(String(repeating: "x", count: 32))…")
    }

    @Test func runDefaultTimeoutUsesTwelveSecondsAndDistinguishesHealthyFromTimeout() async throws {
        let recorded = DurationCapture()
        let sleepGate = HealthSleepGate()
        let fastRunner = FakeSubprocessRunner()
        fastRunner.enqueue("health", .success(stdout: Data("ok\n".utf8)))

        let healthy = await JournalHealthCheck.run(
            journalBinary: journalBinary,
            runner: fastRunner,
            sleep: { duration in
                recorded.append(duration)
                try await sleepGate.wait()
            }
        )
        #expect(healthy == .healthy)
        #expect(recorded.values == [.seconds(12)])

        let slowRunner = BlockingFakeRunner()
        let timedOut = await JournalHealthCheck.run(
            journalBinary: journalBinary,
            runner: slowRunner,
            sleep: { duration in
                recorded.append(duration)
                // Expire immediately without wall-clock sleep.
            }
        )
        guard case .unknown(let diagnostic) = timedOut else {
            Issue.record("expected unknown timeout, got \(timedOut)")
            return
        }
        #expect(diagnostic.timedOut)
        #expect(recorded.values == [.seconds(12), .seconds(12)])
    }

    @Test func runTimeoutTerminatesChildSubprocessBeforeReturning() async throws {
        let script = try makeSleepingWrapperScript()
        defer { try? FileManager.default.removeItem(at: script.deletingLastPathComponent()) }
        let pidFile = script.deletingLastPathComponent().appendingPathComponent("pid.txt")

        let start = Date()
        let result = await JournalHealthCheck.run(
            journalBinary: script,
            runner: SubprocessRunner(timeoutGracePeriod: .milliseconds(50)),
            environment: ["HEALTH_TEST_PID_FILE": pidFile.path],
            timeout: 0.3
        )
        let elapsed = Date().timeIntervalSince(start)

        guard case .unknown(let diagnostic) = result else {
            Issue.record("expected unknown timeout, got \(result)")
            return
        }
        #expect(diagnostic.timedOut)
        #expect(elapsed < 5.0)
        let pid = try readPID(from: pidFile)
        #expect(Darwin.kill(pid, 0) != 0 && errno == ESRCH)
    }

    @Test func runOuterCancellationTerminatesChildAndReturnsNonTimedOutUnknown() async throws {
        let script = try makeSleepingWrapperScript()
        defer { try? FileManager.default.removeItem(at: script.deletingLastPathComponent()) }
        let pidFile = script.deletingLastPathComponent().appendingPathComponent("pid.txt")

        let task = Task {
            await JournalHealthCheck.run(
                journalBinary: script,
                runner: SubprocessRunner(timeoutGracePeriod: .milliseconds(50)),
                environment: ["HEALTH_TEST_PID_FILE": pidFile.path],
                timeout: 12.0
            )
        }

        let pid = try await waitForPID(at: pidFile)
        let start = Date()
        task.cancel()
        let result = await task.value
        let elapsed = Date().timeIntervalSince(start)

        guard case .unknown(let diagnostic) = result else {
            Issue.record("expected unknown on outer cancellation, got \(result)")
            return
        }
        #expect(!diagnostic.timedOut)
        #expect(elapsed < 5.0)
        #expect(Darwin.kill(pid, 0) != 0 && errno == ESRCH)
    }

    @Test func runOuterCancellationDoesNotLeakHealthyFromNonThrowingRunner() async {
        // Deterministically force Child 1 (the non-throwing runner) to win group.next()
        // while Task.isCancelled == true so the post-group try Task.checkCancellation() guard
        // is directly exercised (deleting it causes this test to fail 100% of the time).
        let started = HealthAsyncSignal()
        let child1Returned = HealthAsyncSignal()
        let runner = NonThrowingCancelRunner(started: started, returned: child1Returned)

        let task = Task {
            await JournalHealthCheck.run(
                journalBinary: journalBinary,
                runner: runner,
                timeout: 12.0,
                sleep: { _ in
                    // Hold the sleep child until after Child 1 has returned .value(exitCode: 0).
                    await child1Returned.wait()
                    await Task.yield()
                    try Task.checkCancellation()
                }
            )
        }
        await started.wait()
        task.cancel()
        let result = await task.value

        #expect(runner.runCount == 1)
        guard case .unknown(let diagnostic) = result else {
            Issue.record("expected unknown on cancelled non-throwing runner, got \(result)")
            return
        }
        #expect(!diagnostic.timedOut)
    }

    private func makeSleepingWrapperScript() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("journal-health-script-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let script = dir.appendingPathComponent("solstone")
        let body = """
        #!/bin/sh
        printf '%s\\n' "$$" > "${HEALTH_TEST_PID_FILE}.tmp"
        mv "${HEALTH_TEST_PID_FILE}.tmp" "${HEALTH_TEST_PID_FILE}"
        exec /bin/sleep 30
        """
        try body.write(to: script, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
        return script
    }

    private func readPID(from file: URL) throws -> pid_t {
        let raw = try String(contentsOf: file, encoding: .utf8).trimmingCharacters(in: .whitespacesAndNewlines)
        return try #require(pid_t(raw))
    }

    private func waitForPID(at file: URL) async throws -> pid_t {
        let deadline = ContinuousClock.now.advanced(by: .seconds(5))
        while ContinuousClock.now < deadline {
            if let pid = try? readPID(from: file) {
                return pid
            }
            try await Task.sleep(for: .milliseconds(10))
        }
        throw FakeRunError(message: "timed out waiting for wrapper script PID file")
    }
}

private final class DurationCapture: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [Duration] = []

    var values: [Duration] { lock.withLock { recorded } }

    func append(_ duration: Duration) { lock.withLock { recorded.append(duration) } }
}

private final class HealthSleepGate: @unchecked Sendable {
    func wait() async throws {
        try await Task.sleep(for: .seconds(60))
    }
}

private final class HealthAsyncSignal: @unchecked Sendable {
    private let lock = NSLock()
    private var signalled = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    func signal() {
        let pending: [CheckedContinuation<Void, Never>] = lock.withLock {
            guard !signalled else { return [] }
            signalled = true
            let current = waiters
            waiters = []
            return current
        }
        for waiter in pending { waiter.resume() }
    }

    func wait() async {
        await withCheckedContinuation { continuation in
            let alreadySignalled: Bool = lock.withLock {
                if signalled { return true }
                waiters.append(continuation)
                return false
            }
            if alreadySignalled { continuation.resume() }
        }
    }
}

private final class NonThrowingCancelRunner: SubprocessRunning, @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    private let started: HealthAsyncSignal
    private let returned: HealthAsyncSignal

    var runCount: Int { lock.withLock { count } }

    init(started: HealthAsyncSignal, returned: HealthAsyncSignal) {
        self.started = started
        self.returned = returned
    }

    func run(
        executable: URL,
        arguments: [String],
        environment: [String: String]?,
        timeout: Duration?,
        stdoutHandler: @escaping @Sendable (Data) -> Void,
        stderrHandler: @escaping @Sendable (Data) -> Void
    ) async throws -> SubprocessResult {
        lock.withLock { count += 1 }
        started.signal()
        try? await Task.sleep(for: .seconds(30))
        stdoutHandler(Data("ok\n".utf8))
        returned.signal()
        return SubprocessResult(exitCode: 0, terminationReason: .exit)
    }

    func cancelAll() {}
}

private final class BlockingFakeRunner: SubprocessRunning, @unchecked Sendable {
    func run(
        executable: URL,
        arguments: [String],
        environment: [String: String]?,
        timeout: Duration?,
        stdoutHandler: @escaping @Sendable (Data) -> Void,
        stderrHandler: @escaping @Sendable (Data) -> Void
    ) async throws -> SubprocessResult {
        try await Task.sleep(for: .seconds(30))
        return SubprocessResult(exitCode: 0, terminationReason: .exit)
    }

    func cancelAll() {}
}
