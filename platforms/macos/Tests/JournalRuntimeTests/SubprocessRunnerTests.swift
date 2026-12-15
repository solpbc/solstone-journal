// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation
import Darwin
import Testing
@testable import JournalRuntime

@Suite("SubprocessRunner")
struct SubprocessRunnerTests {
    @Test func subprocessRunner_drainsLargeInterleavedOutput() async throws {
        let runner = SubprocessRunner()
        let stdout = LockedData()
        let stderr = LockedData()

        let result = try await runner.run(
            executable: URL(fileURLWithPath: "/bin/bash"),
            arguments: ["-c", "for i in $(seq 1 5000); do echo \"stdout line $i\"; echo \"stderr line $i\" >&2; done"],
            environment: nil,
            stdoutHandler: { stdout.append($0) },
            stderrHandler: { stderr.append($0) }
        )

        #expect(result.exitCode == 0)
        #expect(stdout.count > 64 * 1024)
        #expect(stderr.count > 64 * 1024)
        #expect(stdout.string.contains("stdout line 5000"))
        #expect(stderr.string.contains("stderr line 5000"))
    }

    @Test func subprocessRunner_capturesExitCode() async throws {
        let runner = SubprocessRunner()
        let result = try await runner.run(
            executable: URL(fileURLWithPath: "/bin/bash"),
            arguments: ["-c", "exit 7"],
            environment: nil,
            stdoutHandler: { _ in },
            stderrHandler: { _ in }
        )

        #expect(result.exitCode == 7)
    }

    @Test func subprocessRunner_throwsOnInvalidExecutable() async {
        let runner = SubprocessRunner()
        var didThrow = false
        do {
            _ = try await runner.run(
                executable: URL(fileURLWithPath: "/tmp/not-a-real-solstone-executable"),
                arguments: [],
                environment: nil,
                stdoutHandler: { _ in },
                stderrHandler: { _ in }
            )
        } catch {
            didThrow = true
        }

        #expect(didThrow)
    }

    @Test func cancel_terminatesProcessesWithinGrace() async throws {
        let runner = SubprocessRunner()
        let task = Task {
            try await runner.run(
                executable: URL(fileURLWithPath: "/bin/bash"),
                arguments: ["-c", "trap '' TERM; sleep 30"],
                environment: nil,
                stdoutHandler: { _ in },
                stderrHandler: { _ in }
            )
        }

        try await Task.sleep(for: .milliseconds(200))
        let start = Date()
        runner.cancelAll()
        let result = try await task.value
        let elapsed = Date().timeIntervalSince(start)

        #expect(elapsed < 3.0)
        #expect(result.terminationReason == .uncaughtSignal)
        #expect(result.exitCode == SIGKILL || result.exitCode == SIGTERM)
    }

    @Test func timeoutTerminatesProcess() async throws {
        let signals = LockedSignals()
        let runner = SubprocessRunner(
            pidExists: { pid in
                if Darwin.kill(pid, 0) == 0 { return true }
                return errno == EPERM
            },
            terminate: { pid, signal in
                signals.append(signal)
                return Darwin.kill(pid, signal)
            },
            timeoutGracePeriod: .milliseconds(10)
        )

        let result = try await runner.run(
            executable: URL(fileURLWithPath: "/bin/sleep"),
            arguments: ["30"],
            environment: nil,
            timeout: .milliseconds(50),
            stdoutHandler: { _ in },
            stderrHandler: { _ in }
        )

        #expect(result.terminationReason == .uncaughtSignal)
        #expect(signals.values.contains(SIGTERM))
    }

    @Test func timeoutHandleScheduleAfterCancelDoesNotTerminate() async throws {
        let signals = LockedSignals()
        let handle = SubprocessTimeoutHandle()

        handle.cancel()
        handle.schedule(
            timeout: .milliseconds(10),
            gracePeriod: .milliseconds(1),
            pid: 12345,
            pidExists: { _ in true },
            terminate: { _, signal in
                signals.append(signal)
                return 0
            }
        )
        try await Task.sleep(for: .milliseconds(50))

        #expect(signals.values.isEmpty)
    }

    @Test func cancellationBoxStateMachineCoversPreCancelStartRaceAndPostFinish() async throws {
        // 1. Cancel before prepareStart prevents spawn without signaling.
        let preSignals = LockedSignals()
        let preBox = SubprocessCancellationBox(
            gracePeriod: .milliseconds(10),
            pidExists: { _ in true },
            terminate: { _, sig in preSignals.append(sig); return 0 }
        )
        preBox.cancel()
        #expect(preBox.prepareStart() == false)
        #expect(preBox.wasCancelled)
        #expect(preSignals.values.isEmpty)

        // 2. Cancel between prepareStart and markStarted escalates on markStarted.
        let midSignals = LockedSignals()
        let sigkillSent = AsyncSignal()
        let midBox = SubprocessCancellationBox(
            gracePeriod: .milliseconds(15),
            pidExists: { _ in true },
            terminate: { _, sig in
                midSignals.append(sig)
                if sig == SIGKILL { sigkillSent.signal() }
                return 0
            }
        )
        #expect(midBox.prepareStart() == true)
        midBox.cancel()
        #expect(midSignals.values.isEmpty)
        midBox.markStarted(pid: 4242)
        await sigkillSent.wait()
        #expect(midSignals.values == [SIGTERM, SIGKILL])
        midBox.markFinished()
        #expect(midBox.wasCancelled)

        // 2b. Cancel after triggerTimeout reuses existing escalation without sending a second SIGTERM.
        let overlapSignals = LockedSignals()
        let overlapSigkill = AsyncSignal()
        let overlapBox = SubprocessCancellationBox(
            gracePeriod: .milliseconds(25),
            pidExists: { _ in true },
            terminate: { _, sig in
                overlapSignals.append(sig)
                if sig == SIGKILL { overlapSigkill.signal() }
                return 0
            }
        )
        #expect(overlapBox.prepareStart() == true)
        overlapBox.markStarted(pid: 6161)
        overlapBox.triggerTimeout()
        overlapBox.cancel()
        await overlapSigkill.wait()
        #expect(overlapSignals.values == [SIGTERM, SIGKILL])
        overlapBox.markFinished()
        #expect(overlapBox.wasCancelled)

        // 3. markFinished before markStarted under cancellation never signals or schedules SIGKILL.
        let fastSignals = LockedSignals()
        let fastBox = SubprocessCancellationBox(
            gracePeriod: .milliseconds(10),
            pidExists: { _ in true },
            terminate: { _, sig in fastSignals.append(sig); return 0 }
        )
        #expect(fastBox.prepareStart() == true)
        fastBox.cancel()
        fastBox.markFinished()
        fastBox.markStarted(pid: 9999)
        try await Task.sleep(for: .milliseconds(40))
        #expect(fastSignals.values.isEmpty)
        #expect(fastBox.wasCancelled)

        // 4. Cancel after natural markFinished is a no-op and preserves wasCancelled == false.
        let postSignals = LockedSignals()
        let postBox = SubprocessCancellationBox(
            gracePeriod: .milliseconds(10),
            pidExists: { _ in true },
            terminate: { _, sig in postSignals.append(sig); return 0 }
        )
        #expect(postBox.prepareStart() == true)
        postBox.markStarted(pid: 5555)
        postBox.markFinished()
        postBox.cancel()
        try await Task.sleep(for: .milliseconds(40))
        #expect(postSignals.values.isEmpty)
        #expect(!postBox.wasCancelled)
    }

    @Test func taskCancellationEscalatesToSigkillWithoutAffectingSiblingProcess() async throws {
        let signals = LockedSignals()
        let targetPID = LockedPID()
        let runner = SubprocessRunner(
            pidExists: { pid in
                if Darwin.kill(pid, 0) == 0 { return true }
                return errno == EPERM
            },
            terminate: { pid, signal in
                if pid == targetPID.value {
                    signals.append(signal)
                }
                return Darwin.kill(pid, signal)
            },
            timeoutGracePeriod: .milliseconds(50)
        )

        let targetReady = AsyncSignal()
        let siblingReady = AsyncSignal()

        let targetTask = Task {
            try await runner.run(
                executable: URL(fileURLWithPath: "/bin/bash"),
                arguments: ["-c", "trap '' TERM; echo $$; exec /bin/sleep 30"],
                environment: nil,
                stdoutHandler: { data in
                    if let text = String(data: data, encoding: .utf8),
                       let line = text.split(separator: "\n").first,
                       let pid = Int32(line.trimmingCharacters(in: .whitespacesAndNewlines)) {
                        targetPID.set(pid)
                        targetReady.signal()
                    }
                },
                stderrHandler: { _ in }
            )
        }

        let siblingTask = Task {
            try await runner.run(
                executable: URL(fileURLWithPath: "/bin/bash"),
                arguments: ["-c", "echo sibling; /bin/sleep 0.6"],
                environment: nil,
                stdoutHandler: { data in
                    if String(data: data, encoding: .utf8)?.contains("sibling") == true {
                        siblingReady.signal()
                    }
                },
                stderrHandler: { _ in }
            )
        }

        await targetReady.wait()
        await siblingReady.wait()

        let start = Date()
        targetTask.cancel()

        var threwCancellation = false
        do {
            _ = try await targetTask.value
        } catch is CancellationError {
            threwCancellation = true
        }
        let elapsed = Date().timeIntervalSince(start)
        let pid = try #require(targetPID.value)

        #expect(threwCancellation)
        #expect(elapsed < 5.0)
        #expect(signals.values == [SIGTERM, SIGKILL])
        #expect(Darwin.kill(pid, 0) != 0 && errno == ESRCH)

        let siblingResult = try await siblingTask.value
        #expect(siblingResult.exitCode == 0)
        #expect(siblingResult.terminationReason == .exit)
    }

    @Test func taskCancellationThrowsCancellationErrorThroughForceResume() async throws {
        let runner = SubprocessRunner(timeoutGracePeriod: .milliseconds(50))
        let ready = AsyncSignal()
        let holderPID = LockedPID()
        defer {
            if let pid = holderPID.value {
                _ = Darwin.kill(pid, SIGKILL)
            }
        }

        // Background sleep holds stdout open for 3 s (well past the 500 ms forceResume timer)
        // so only forceResume can resume the continuation within < 2.0 s.
        let task = Task {
            try await runner.run(
                executable: URL(fileURLWithPath: "/bin/bash"),
                arguments: ["-c", "/bin/sleep 3 & echo ready:$!; exec /bin/sleep 30"],
                environment: nil,
                stdoutHandler: { data in
                    if let text = String(data: data, encoding: .utf8),
                       let range = text.range(of: "ready:") {
                        let tail = text[range.upperBound...].split(separator: "\n").first ?? ""
                        if let pid = pid_t(tail.trimmingCharacters(in: .whitespacesAndNewlines)) {
                            holderPID.set(pid)
                        }
                        ready.signal()
                    }
                },
                stderrHandler: { _ in }
            )
        }

        await ready.wait()
        let start = Date()
        task.cancel()

        var threwCancellation = false
        do {
            _ = try await task.value
        } catch is CancellationError {
            threwCancellation = true
        }
        let elapsed = Date().timeIntervalSince(start)
        #expect(threwCancellation)
        #expect(elapsed < 2.0)
    }
}

private final class LockedPID: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: pid_t?

    var value: pid_t? { lock.withLock { stored } }

    func set(_ pid: pid_t) { lock.withLock { stored = pid } }
}

private final class AsyncSignal: @unchecked Sendable {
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

private final class LockedData: @unchecked Sendable {
    private let lock = NSLock()
    private var data = Data()

    var count: Int {
        lock.lock()
        defer { lock.unlock() }
        return data.count
    }

    var string: String {
        lock.lock()
        defer { lock.unlock() }
        return String(data: data, encoding: .utf8) ?? ""
    }

    func append(_ chunk: Data) {
        lock.lock()
        data.append(chunk)
        lock.unlock()
    }
}

private final class LockedSignals: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [Int32] = []

    var values: [Int32] {
        lock.lock()
        defer { lock.unlock() }
        return recorded
    }

    func append(_ signal: Int32) {
        lock.lock()
        recorded.append(signal)
        lock.unlock()
    }
}
