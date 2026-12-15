// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Darwin
import Dispatch
import Foundation

public protocol SubprocessRunning: Sendable {
    func run(
        executable: URL,
        arguments: [String],
        environment: [String: String]?,
        timeout: Duration?,
        stdoutHandler: @escaping @Sendable (Data) -> Void,
        stderrHandler: @escaping @Sendable (Data) -> Void
    ) async throws -> SubprocessResult

    func cancelAll()
}

extension SubprocessRunning {
    public func run(
        executable: URL,
        arguments: [String],
        environment: [String: String]?,
        stdoutHandler: @escaping @Sendable (Data) -> Void,
        stderrHandler: @escaping @Sendable (Data) -> Void
    ) async throws -> SubprocessResult {
        try await run(
            executable: executable,
            arguments: arguments,
            environment: environment,
            timeout: nil,
            stdoutHandler: stdoutHandler,
            stderrHandler: stderrHandler
        )
    }
}

public struct SubprocessResult: Sendable, Equatable {
    public let exitCode: Int32
    public let terminationReason: Process.TerminationReason

    public init(exitCode: Int32, terminationReason: Process.TerminationReason) {
        self.exitCode = exitCode
        self.terminationReason = terminationReason
    }
}

public final class SubprocessRunner: SubprocessRunning {
    private let registry = RunningProcessRegistry()
    private let pidExists: @Sendable (pid_t) -> Bool
    private let terminate: @Sendable (pid_t, Int32) -> Int32
    private let timeoutGracePeriod: Duration
    private let currentDirectoryURL: URL?

    public init(
        pidExists: @escaping @Sendable (pid_t) -> Bool = { pid in
            if Darwin.kill(pid, 0) == 0 { return true }
            return errno == EPERM
        },
        terminate: @escaping @Sendable (pid_t, Int32) -> Int32 = { pid, signal in
            Darwin.kill(pid, signal)
        },
        timeoutGracePeriod: Duration = .seconds(2),
        currentDirectoryURL: URL? = nil
    ) {
        self.pidExists = pidExists
        self.terminate = terminate
        self.timeoutGracePeriod = timeoutGracePeriod
        self.currentDirectoryURL = currentDirectoryURL
    }

    public func run(
        executable: URL,
        arguments: [String],
        environment: [String: String]?,
        timeout: Duration?,
        stdoutHandler: @escaping @Sendable (Data) -> Void,
        stderrHandler: @escaping @Sendable (Data) -> Void
    ) async throws -> SubprocessResult {
        try Task.checkCancellation()
        let timeoutHandle = SubprocessTimeoutHandle()
        let cancellationBox = SubprocessCancellationBox(
            gracePeriod: timeoutGracePeriod,
            pidExists: pidExists,
            terminate: terminate,
            onCancel: { [timeoutHandle] in timeoutHandle.cancel() }
        )

        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { continuation in
                guard cancellationBox.prepareStart() else {
                    continuation.resume(throwing: CancellationError())
                    return
                }

                let process = Process()
                process.executableURL = executable
                process.currentDirectoryURL = currentDirectoryURL
                process.arguments = arguments
                // Explicit inheritance: when caller passes nil, fall back to the .app's
                // own environment. process.environment = nil documents as "inherit" but
                // in Foundation.Process under some launch contexts an empty/minimal env
                // is delivered to the subprocess instead. Pass the calling process's env
                // explicitly to guarantee PATH and friends survive into the subprocess.
                // (Verified 2026-05-12 during solstone-macos installer cold smoke —
                // journal doctor checks for npx/ioreg/lsof failed because PATH arrived
                // empty in the subprocess despite the parent .app having a rich PATH.)
                process.environment = environment ?? ProcessInfo.processInfo.environment

                let stdoutPipe = Pipe()
                let stderrPipe = Pipe()
                process.standardOutput = stdoutPipe
                process.standardError = stderrPipe

                let stdoutDrain = DrainBuffer(
                    fileDescriptor: stdoutPipe.fileHandleForReading.fileDescriptor,
                    chunkHandler: stdoutHandler
                )
                let stderrDrain = DrainBuffer(
                    fileDescriptor: stderrPipe.fileHandleForReading.fileDescriptor,
                    chunkHandler: stderrHandler
                )

                let processToken = UUID()
                let sources = LockedReadSources()
                let completion = SubprocessCompletion(
                    continuation: continuation,
                    isCancelled: { [cancellationBox] in cancellationBox.wasCancelled },
                    cleanup: { [registry, processToken, timeoutHandle, cancellationBox, sources, stdoutPipe, stderrPipe] in
                        timeoutHandle.cancel()
                        cancellationBox.markFinished()
                        sources.cancelAll()
                        registry.deregister(processToken)
                        withExtendedLifetime((stdoutPipe, stderrPipe)) {}
                    }
                )

                process.terminationHandler = { proc in
                    timeoutHandle.cancel()
                    cancellationBox.markFinished()
                    let result = SubprocessResult(
                        exitCode: proc.terminationStatus,
                        terminationReason: proc.terminationReason
                    )
                    if stdoutDrain.drainAvailable() {
                        Task {
                            await completion.markStdoutEOF()
                        }
                    }
                    if stderrDrain.drainAvailable() {
                        Task {
                            await completion.markStderrEOF()
                        }
                    }
                    Task {
                        await completion.setResult(result)
                    }
                    DispatchQueue.global(qos: .utility).asyncAfter(deadline: .now() + .milliseconds(500)) {
                        Task {
                            await completion.forceResume(result)
                        }
                        sources.cancelAll()
                    }
                }

                do {
                    registry.register(process, token: processToken)
                    try process.run()
                    let pid = process.processIdentifier
                    cancellationBox.markStarted(pid: pid)
                    if let timeout, !cancellationBox.wasCancelled {
                        timeoutHandle.schedule(timeout: timeout) { [cancellationBox] in
                            cancellationBox.triggerTimeout()
                        }
                    }

                    let queue = DispatchQueue(label: "app.solstone.observer.subprocess.\(UUID().uuidString)")
                    sources.installAndResume {
                        let stdoutSource = DispatchSource.makeReadSource(
                            fileDescriptor: stdoutDrain.fileDescriptor,
                            queue: queue
                        )
                        let stderrSource = DispatchSource.makeReadSource(
                            fileDescriptor: stderrDrain.fileDescriptor,
                            queue: queue
                        )
                        stdoutSource.setEventHandler { [stdoutDrain, completion] in
                            if stdoutDrain.drainAvailable() {
                                stdoutSource.cancel()
                                Task {
                                    await completion.markStdoutEOF()
                                }
                            }
                        }
                        stderrSource.setEventHandler { [stderrDrain, completion] in
                            if stderrDrain.drainAvailable() {
                                stderrSource.cancel()
                                Task {
                                    await completion.markStderrEOF()
                                }
                            }
                        }
                        return (stdoutSource, stderrSource)
                    }
                } catch {
                    timeoutHandle.cancel()
                    cancellationBox.markFinished()
                    registry.deregister(processToken)
                    continuation.resume(throwing: error)
                }
            }
        } onCancel: {
            cancellationBox.cancel()
        }
    }

    public func cancelAll() {
        registry.cancelAll()
    }
}

internal final class SubprocessCancellationBox: @unchecked Sendable {
    private enum State {
        case idle
        case starting
        case running(pid: pid_t)
        case timedOutRunning(pid: pid_t, escalationTask: Task<Void, Never>)
        case cancelledBeforeStart
        case cancelledWhileStarting
        case cancelledRunning(pid: pid_t, escalationTask: Task<Void, Never>)
        case finished(wasCancelled: Bool)
    }

    private let lock = NSLock()
    private var state: State = .idle
    private let gracePeriod: Duration
    private let pidExists: @Sendable (pid_t) -> Bool
    private let terminate: @Sendable (pid_t, Int32) -> Int32
    private let onCancel: @Sendable () -> Void

    init(
        gracePeriod: Duration,
        pidExists: @escaping @Sendable (pid_t) -> Bool,
        terminate: @escaping @Sendable (pid_t, Int32) -> Int32,
        onCancel: @escaping @Sendable () -> Void = {}
    ) {
        self.gracePeriod = gracePeriod
        self.pidExists = pidExists
        self.terminate = terminate
        self.onCancel = onCancel
    }

    var wasCancelled: Bool {
        lock.withLock {
            switch state {
            case .idle, .starting, .running, .timedOutRunning:
                return false
            case .cancelledBeforeStart, .cancelledWhileStarting, .cancelledRunning:
                return true
            case .finished(let cancelled):
                return cancelled
            }
        }
    }

    func prepareStart() -> Bool {
        lock.withLock {
            switch state {
            case .idle:
                state = .starting
                return true
            case .cancelledBeforeStart:
                state = .finished(wasCancelled: true)
                return false
            case .starting, .running, .timedOutRunning, .cancelledWhileStarting, .cancelledRunning, .finished:
                return false
            }
        }
    }

    func markStarted(pid: pid_t) {
        var shouldInvokeOnCancel = false
        lock.withLock {
            switch state {
            case .starting:
                state = .running(pid: pid)
            case .cancelledWhileStarting:
                shouldInvokeOnCancel = true
                let escalation = startEscalationLocked(pid: pid)
                state = .cancelledRunning(pid: pid, escalationTask: escalation)
            case .idle, .running, .timedOutRunning, .cancelledBeforeStart, .cancelledRunning, .finished:
                break
            }
        }
        if shouldInvokeOnCancel {
            onCancel()
        }
    }

    func triggerTimeout() {
        lock.withLock {
            guard case .running(let pid) = state else { return }
            let escalation = startEscalationLocked(pid: pid)
            state = .timedOutRunning(pid: pid, escalationTask: escalation)
        }
    }

    func cancel() {
        var shouldInvokeOnCancel = false
        lock.withLock {
            switch state {
            case .idle:
                state = .cancelledBeforeStart
                shouldInvokeOnCancel = true
            case .starting:
                state = .cancelledWhileStarting
                shouldInvokeOnCancel = true
            case .running(let pid):
                shouldInvokeOnCancel = true
                let escalation = startEscalationLocked(pid: pid)
                state = .cancelledRunning(pid: pid, escalationTask: escalation)
            case .timedOutRunning(let pid, let escalation):
                // Escalation is already in flight; preserve the existing grace timer without re-sending SIGTERM.
                shouldInvokeOnCancel = true
                state = .cancelledRunning(pid: pid, escalationTask: escalation)
            case .cancelledBeforeStart, .cancelledWhileStarting, .cancelledRunning, .finished:
                break
            }
        }
        if shouldInvokeOnCancel {
            onCancel()
        }
    }

    func markFinished() {
        let taskToCancel: Task<Void, Never>? = lock.withLock {
            switch state {
            case .idle, .starting, .running:
                state = .finished(wasCancelled: false)
                return nil
            case .timedOutRunning(_, let escalation):
                state = .finished(wasCancelled: false)
                return escalation
            case .cancelledBeforeStart, .cancelledWhileStarting:
                state = .finished(wasCancelled: true)
                return nil
            case .cancelledRunning(_, let escalation):
                state = .finished(wasCancelled: true)
                return escalation
            case .finished:
                return nil
            }
        }
        taskToCancel?.cancel()
    }

    private func startEscalationLocked(pid: pid_t) -> Task<Void, Never> {
        _ = terminate(pid, SIGTERM)
        let gracePeriod = self.gracePeriod
        let pidExists = self.pidExists
        let terminate = self.terminate
        return Task.detached { [weak self] in
            try? await Task.sleep(for: gracePeriod)
            guard !Task.isCancelled, let self else { return }
            self.lock.withLock {
                let activePID: pid_t
                switch self.state {
                case .timedOutRunning(let p, _), .cancelledRunning(let p, _):
                    activePID = p
                default:
                    return
                }
                guard activePID == pid else { return }
                if pidExists(pid) {
                    _ = terminate(pid, SIGKILL)
                }
            }
        }
    }
}

internal final class SubprocessTimeoutHandle: @unchecked Sendable {
    private let lock = NSLock()
    private var task: Task<Void, Never>?
    private var cancelled = false

    func schedule(
        timeout: Duration,
        onTimeout: @escaping @Sendable () -> Void
    ) {
        let newTask = Task.detached { [weak self] in
            try? await Task.sleep(for: timeout)
            guard !Task.isCancelled, self?.isCancelled == false else { return }
            onTimeout()
        }
        install(newTask)
    }

    func schedule(
        timeout: Duration,
        gracePeriod: Duration,
        pid: pid_t,
        pidExists: @escaping @Sendable (pid_t) -> Bool,
        terminate: @escaping @Sendable (pid_t, Int32) -> Int32
    ) {
        let box = SubprocessCancellationBox(
            gracePeriod: gracePeriod,
            pidExists: pidExists,
            terminate: terminate
        )
        _ = box.prepareStart()
        box.markStarted(pid: pid)
        schedule(timeout: timeout) {
            box.triggerTimeout()
        }
    }

    private func install(_ newTask: Task<Void, Never>) {
        var shouldCancel = false
        lock.lock()
        if cancelled {
            shouldCancel = true
        } else {
            task = newTask
        }
        lock.unlock()
        if shouldCancel {
            newTask.cancel()
        }
    }

    func cancel() {
        lock.lock()
        cancelled = true
        let current = task
        task = nil
        lock.unlock()
        current?.cancel()
    }

    private var isCancelled: Bool {
        lock.lock()
        defer { lock.unlock() }
        return cancelled
    }
}

private final class LockedReadSources: @unchecked Sendable {
    private let lock = NSLock()
    private var cancelled = false
    private var sources: [any DispatchSourceRead] = []

    func installAndResume(_ make: () -> (any DispatchSourceRead, any DispatchSourceRead)) {
        lock.withLock {
            guard !cancelled else { return }
            let (stdoutSource, stderrSource) = make()
            sources = [stdoutSource, stderrSource]
            stdoutSource.resume()
            stderrSource.resume()
        }
    }

    func cancelAll() {
        let toCancel: [any DispatchSourceRead] = lock.withLock {
            cancelled = true
            let current = sources
            sources = []
            return current
        }
        for source in toCancel {
            source.cancel()
        }
    }
}

private final class DrainBuffer: @unchecked Sendable {
    internal let fileDescriptor: Int32

    private let lock = NSLock()
    private var didReachEOF = false
    private let chunkHandler: @Sendable (Data) -> Void

    init(fileDescriptor: Int32, chunkHandler: @escaping @Sendable (Data) -> Void) {
        self.fileDescriptor = fileDescriptor
        self.chunkHandler = chunkHandler

        let flags = fcntl(fileDescriptor, F_GETFL)
        if flags >= 0 {
            _ = fcntl(fileDescriptor, F_SETFL, flags | O_NONBLOCK)
        }
    }

    func drainAvailable() -> Bool {
        if isEOF {
            return true
        }

        var reachedEOF = false
        while true {
            var buffer = [UInt8](repeating: 0, count: 8192)
            let count = Darwin.read(fileDescriptor, &buffer, buffer.count)

            if count > 0 {
                chunkHandler(Data(buffer.prefix(count)))
                continue
            }

            if count == 0 {
                reachedEOF = true
                break
            }

            if errno == EAGAIN || errno == EWOULDBLOCK {
                break
            }

            reachedEOF = true
            break
        }

        if reachedEOF {
            markEOF()
        }
        return reachedEOF
    }

    private var isEOF: Bool {
        lock.lock()
        defer { lock.unlock() }
        return didReachEOF
    }

    private func markEOF() {
        lock.lock()
        didReachEOF = true
        lock.unlock()
    }
}

private final class RunningProcessRegistry: @unchecked Sendable {
    private let lock = NSLock()
    private var processes: [UUID: Process] = [:]

    func register(_ process: Process, token: UUID) {
        lock.lock()
        processes[token] = process
        lock.unlock()
    }

    func deregister(_ token: UUID) {
        lock.lock()
        processes[token] = nil
        lock.unlock()
    }

    func cancelAll() {
        lock.lock()
        let active = processes
        lock.unlock()

        for process in active.values {
            if process.isRunning {
                process.terminate()
            }
        }

        let tokens = Array(active.keys)
        DispatchQueue.global(qos: .utility).asyncAfter(deadline: .now() + 2) { [self] in
            killStillRunning(tokens: tokens)
        }
    }

    private func killStillRunning(tokens: [UUID]) {
        lock.lock()
        let active = tokens.compactMap { processes[$0] }
        lock.unlock()

        for process in active {
            if process.isRunning {
                Darwin.kill(process.processIdentifier, SIGKILL)
            }
        }
    }
}

private actor SubprocessCompletion {
    private var stdoutEOF = false
    private var stderrEOF = false
    private var result: SubprocessResult?
    private var didResume = false
    private let continuation: CheckedContinuation<SubprocessResult, Error>
    private let isCancelled: @Sendable () -> Bool
    private let cleanup: @Sendable () -> Void

    init(
        continuation: CheckedContinuation<SubprocessResult, Error>,
        isCancelled: @escaping @Sendable () -> Bool,
        cleanup: @escaping @Sendable () -> Void
    ) {
        self.continuation = continuation
        self.isCancelled = isCancelled
        self.cleanup = cleanup
    }

    func markStdoutEOF() {
        stdoutEOF = true
        resumeIfReady()
    }

    func markStderrEOF() {
        stderrEOF = true
        resumeIfReady()
    }

    func setResult(_ newResult: SubprocessResult) {
        result = newResult
        resumeIfReady()
    }

    func forceResume(_ fallback: SubprocessResult) {
        guard !didResume else { return }
        didResume = true
        let resultToResume = result ?? fallback
        cleanup()
        if isCancelled() {
            continuation.resume(throwing: CancellationError())
        } else {
            continuation.resume(returning: resultToResume)
        }
    }

    private func resumeIfReady() {
        guard !didResume, stdoutEOF, stderrEOF, let result else { return }
        didResume = true
        cleanup()
        if isCancelled() {
            continuation.resume(throwing: CancellationError())
        } else {
            continuation.resume(returning: result)
        }
    }
}
