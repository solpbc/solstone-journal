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
        let runner = FakeDoctorRunner(stdout: Data("ok\n".utf8))

        let result = await JournalHealthCheck.run(journalBinary: journalBinary, runner: runner)

        #expect(result == .healthy)
        #expect(runner.invocations.map(\.executable) == [journalBinary])
        #expect(runner.invocations.first?.arguments == ["journal", "health"])
    }

    @Test func runNonzeroReturnsStoppedDiagnostic() async {
        let runner = FakeDoctorRunner(stderr: Data("/Users/jr/journal failed\n".utf8), exitCode: 1)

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

    @Test func versionRunsJournalVersion() async {
        let runner = FakeDoctorRunner(stdout: Data("solstone 1.2.3\n".utf8))

        let version = await JournalHealthCheck.version(journalBinary: journalBinary, runner: runner)

        #expect(version == "1.2.3")
        #expect(runner.invocations == [
            .init(executable: journalBinary, arguments: ["journal", "--version"])
        ])
    }

    @Test func versionUsesDefaultTimeout() async {
        let runner = FakeSubprocessRunner()
        runner.enqueue("--version", .success(stdout: Data("solstone 1.2.3\n".utf8)))

        let version = await JournalHealthCheck.version(journalBinary: journalBinary, runner: runner)

        #expect(version == "1.2.3")
        #expect(runner.invocations.first?.timeout == .seconds(5))
    }

    @Test func versionTimeoutReturnsNil() async {
        let timeout: Duration = .milliseconds(20)
        let runner = FakeSubprocessRunner()
        runner.enqueue("--version", .success(delay: timeout))

        let version = await JournalHealthCheck.version(journalBinary: journalBinary, runner: runner, timeout: timeout)

        #expect(version == nil)
        #expect(runner.invocations.first?.timeout == timeout)
    }

    @Test func doctorDecodesFixtureChecks() async throws {
        let runner = FakeDoctorRunner(stdout: fixture("sol_doctor_ok"))

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in true }
        )

        guard case .report(let report) = result else {
            Issue.record("expected report, got \(result)")
            return
        }
        #expect(report.checks.count == 4)
        #expect(report.checks[0].name == "python_version")
        #expect(report.checks[0].status == .ok)
        #expect(report.checks[0].severity == "blocker")
        #expect(report.checks[2].fix == "pip install 'solstone[whisper]'")
        #expect(report.summary == DoctorSummary(total: 4, failed: 0, warnings: 2, skipped: 0))
        #expect(runner.invocations.first?.arguments == ["journal", "doctor", "--json"])
        #expect(runner.invocations.first?.executable == journalBinary)
    }

    @Test func doctorNonzeroValidJSONReturnsReport() async {
        let json = #"{"checks":[{"name":"port_available","status":"fail","severity":"blocker","detail":"port busy","fix":"free the port"}],"summary":null}"#
        let runner = FakeDoctorRunner(stdout: Data(json.utf8), exitCode: 1)

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in true }
        )

        guard case .report(let report) = result else {
            Issue.record("expected report, got \(result)")
            return
        }
        #expect(report.checks.count == 1)
        #expect(report.checks[0].name == "port_available")
        #expect(report.checks[0].status == .fail)
        #expect(report.checks[0].fix == "free the port")
    }

    @Test func doctorNonzeroAllOKJSONReturnsReport() async {
        let json = #"{"checks":[{"name":"service","status":"ok","severity":null,"detail":"running","fix":null}],"summary":{"total":1,"failed":0,"warnings":0,"skipped":0}}"#
        let runner = FakeDoctorRunner(stdout: Data(json.utf8), exitCode: 1)

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in true }
        )

        guard case .report(let report) = result else {
            Issue.record("expected report, got \(result)")
            return
        }
        #expect(report.checks.count == 1)
        #expect(report.checks[0].status == .ok)
        #expect(report.summary == DoctorSummary(total: 1, failed: 0, warnings: 0, skipped: 0))
    }

    @Test func doctorMalformedJSONReturnsUnknown() async {
        let runner = FakeDoctorRunner(stdout: Data("{".utf8))

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in true }
        )

        guard case .unknown(let diagnostic) = result else {
            Issue.record("expected unknown, got \(result)")
            return
        }
        #expect(diagnostic.commandLabel == "solstone journal doctor")
        #expect(diagnostic.outputExcerpt?.isEmpty == false)
    }

    @Test func doctorNonzeroMalformedJSONReturnsStopped() async {
        let runner = FakeDoctorRunner(stdout: Data("{".utf8), exitCode: 1)

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in true }
        )

        guard case .stopped(let diagnostic) = result else {
            Issue.record("expected stopped, got \(result)")
            return
        }
        #expect(diagnostic.commandLabel == "solstone journal doctor")
        #expect(diagnostic.exitCode == 1)
    }

    @Test func doctorEmptyOutputExitZeroReturnsUnknownNoOutput() async {
        let runner = FakeDoctorRunner()

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in true }
        )

        guard case .unknown(let diagnostic) = result else {
            Issue.record("expected unknown, got \(result)")
            return
        }
        #expect(diagnostic.commandLabel == "solstone journal doctor")
        #expect(diagnostic.outputExcerpt == "no output")
    }

    @Test func doctorEmptyOutputNonzeroReturnsStopped() async {
        let runner = FakeDoctorRunner(exitCode: 1)

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in true }
        )

        guard case .stopped(let diagnostic) = result else {
            Issue.record("expected stopped, got \(result)")
            return
        }
        #expect(diagnostic.commandLabel == "solstone journal doctor")
        #expect(diagnostic.exitCode == 1)
    }

    @Test func doctorMissingBinaryReturnsSetupNeededWithoutRunning() async {
        let runner = FakeDoctorRunner()

        let result = await JournalHealthCheck.doctor(
            journalBinary: journalBinary,
            runner: runner,
            fileExists: { _ in false }
        )

        #expect(result == .setupNeeded)
        #expect(runner.invocations.isEmpty)
    }

    @Test func doctorUnknownStatusDecodesAsUnknown() throws {
        let status = try JSONDecoder().decode(DoctorStatus.self, from: Data(#""experimental""#.utf8))

        #expect(status == .unknown("experimental"))
        #expect(status != .ok)
    }

    @Test func diagnosticSanitizerCollapsesWhitespaceStripsHomeAndCaps() {
        let long = "/Users/jr/path\n\t" + String(repeating: "x", count: 250)

        let sanitized = sanitizeJournalDiagnosticOutput(long, homeDirectory: "/Users/jr", limit: 40)

        #expect(sanitized == "~/path \(String(repeating: "x", count: 32))…")
    }

    @Test func appProbeChecksMapsPermissions() throws {
        let unknown = appProbeChecks(
            screenRecordingGranted: true,
            microphoneGranted: true,
            permissionCheckComplete: false
        )
        #expect(try #require(unknown.check(named: "screen recording")).status == .warn)
        #expect(try #require(unknown.check(named: "microphone")).status == .warn)

        let denied = appProbeChecks(
            screenRecordingGranted: false,
            microphoneGranted: false,
            permissionCheckComplete: true
        )
        #expect(try #require(denied.check(named: "screen recording")).status == .fail)
        #expect(try #require(denied.check(named: "microphone")).status == .fail)
    }

    @Test func runDefaultTimeoutUsesTwelveSecondsAndDistinguishesHealthyFromTimeout() async throws {
        let recorded = DurationCapture()
        let sleepGate = HealthSleepGate()
        let fastRunner = FakeDoctorRunner(stdout: Data("ok\n".utf8))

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

    @Test func doctorTimeoutAndOuterCancellationTerminateChildSubprocess() async throws {
        let script = try makeSleepingWrapperScript()
        defer { try? FileManager.default.removeItem(at: script.deletingLastPathComponent()) }
        let pidFile = script.deletingLastPathComponent().appendingPathComponent("pid.txt")
        let runner = EnvInjectingSubprocessRunner(
            inner: SubprocessRunner(timeoutGracePeriod: .milliseconds(50)),
            extraEnvironment: ["HEALTH_TEST_PID_FILE": pidFile.path]
        )

        // 1. Timeout terminates child and sets timedOut == true.
        let timeoutStart = Date()
        let timedOut = await JournalHealthCheck.doctor(
            journalBinary: script,
            runner: runner,
            fileExists: { _ in true },
            timeout: 0.3
        )
        guard case .unknown(let timeoutDiag) = timedOut else {
            Issue.record("expected doctor timeout unknown, got \(timedOut)")
            return
        }
        #expect(timeoutDiag.timedOut)
        #expect(Date().timeIntervalSince(timeoutStart) < 5.0)
        let timedOutPID = try readPID(from: pidFile)
        #expect(Darwin.kill(timedOutPID, 0) != 0 && errno == ESRCH)

        // 2. Outer cancellation terminates child and sets timedOut == false.
        try? FileManager.default.removeItem(at: pidFile)
        let cancelTask = Task {
            await JournalHealthCheck.doctor(
                journalBinary: script,
                runner: runner,
                fileExists: { _ in true },
                timeout: 10.0
            )
        }
        let cancelledPID = try await waitForPID(at: pidFile)
        let cancelStart = Date()
        cancelTask.cancel()
        let cancelled = await cancelTask.value
        guard case .unknown(let cancelDiag) = cancelled else {
            Issue.record("expected doctor cancelled unknown, got \(cancelled)")
            return
        }
        #expect(!cancelDiag.timedOut)
        #expect(Date().timeIntervalSince(cancelStart) < 5.0)
        #expect(Darwin.kill(cancelledPID, 0) != 0 && errno == ESRCH)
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

    private func fixture(_ name: String) -> Data {
        let url = Bundle.module.url(forResource: name, withExtension: "json", subdirectory: "Fixtures/installer")!
        return try! Data(contentsOf: url)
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

private final class EnvInjectingSubprocessRunner: SubprocessRunning, @unchecked Sendable {
    private let inner: SubprocessRunning
    private let extraEnvironment: [String: String]

    init(inner: SubprocessRunning, extraEnvironment: [String: String]) {
        self.inner = inner
        self.extraEnvironment = extraEnvironment
    }

    func run(
        executable: URL,
        arguments: [String],
        environment: [String: String]?,
        timeout: Duration?,
        stdoutHandler: @escaping @Sendable (Data) -> Void,
        stderrHandler: @escaping @Sendable (Data) -> Void
    ) async throws -> SubprocessResult {
        var merged = environment ?? ProcessInfo.processInfo.environment
        for (key, value) in extraEnvironment {
            merged[key] = value
        }
        return try await inner.run(
            executable: executable,
            arguments: arguments,
            environment: merged,
            timeout: timeout,
            stdoutHandler: stdoutHandler,
            stderrHandler: stderrHandler
        )
    }

    func cancelAll() { inner.cancelAll() }
}

private final class FakeDoctorRunner: SubprocessRunning, @unchecked Sendable {
    struct Invocation: Sendable, Equatable {
        let executable: URL
        let arguments: [String]
    }

    private let lock = NSLock()
    private var recordedInvocations: [Invocation] = []
    private let stdout: Data
    private let stderr: Data
    private let exitCode: Int32

    var invocations: [Invocation] {
        lock.withLock { recordedInvocations }
    }

    init(stdout: Data = Data(), stderr: Data = Data(), exitCode: Int32 = 0) {
        self.stdout = stdout
        self.stderr = stderr
        self.exitCode = exitCode
    }

    func run(
        executable: URL,
        arguments: [String],
        environment: [String: String]?,
        timeout: Duration?,
        stdoutHandler: @escaping @Sendable (Data) -> Void,
        stderrHandler: @escaping @Sendable (Data) -> Void
    ) async throws -> SubprocessResult {
        if executable.lastPathComponent == "sol" {
            Issue.record("unexpected sol subprocess invocation: \(executable.path) \(arguments.joined(separator: " "))")
            throw FakeRunError(message: "unexpected sol subprocess invocation")
        }
        lock.withLock {
            recordedInvocations.append(Invocation(executable: executable, arguments: arguments))
        }
        stdoutHandler(stdout)
        stderrHandler(stderr)
        return SubprocessResult(exitCode: exitCode, terminationReason: .exit)
    }

    func cancelAll() {}
}

private extension Array where Element == DoctorCheck {
    func check(named name: String) -> DoctorCheck? {
        first { $0.name == name }
    }
}
