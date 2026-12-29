import Foundation
import os
import SolstoneCore

public struct JournalDiagnostic: Equatable, Sendable {
    public let commandLabel: String
    public let timedOut: Bool
    public let exitCode: Int32?
    public let outputExcerpt: String?

    public init(
        commandLabel: String,
        timedOut: Bool = false,
        exitCode: Int32? = nil,
        outputExcerpt: String? = nil
    ) {
        self.commandLabel = commandLabel
        self.timedOut = timedOut
        self.exitCode = exitCode
        self.outputExcerpt = outputExcerpt
    }
}

public enum JournalRuntimeStatus: Equatable, Sendable {
    case unobserved
    case running
    case stopped(JournalDiagnostic)
    case stoppedByUser
    case restarting(generation: UInt64?)
    case setupNeeded
    case unknown(JournalDiagnostic)

    public var diagnostic: JournalDiagnostic? {
        switch self {
        case .stopped(let diagnostic), .unknown(let diagnostic):
            return diagnostic
        case .unobserved, .running, .stoppedByUser, .restarting(_), .setupNeeded:
            return nil
        }
    }

    public var isRestarting: Bool {
        if case .restarting(_) = self { return true }
        return false
    }

    public var isSetupNeeded: Bool {
        if case .setupNeeded = self { return true }
        return false
    }

    public var isStoppedByUser: Bool {
        if case .stoppedByUser = self { return true }
        return false
    }

}

public enum JournalHealthCheckResult: Equatable, Sendable {
    case healthy
    case stopped(JournalDiagnostic)
    case unknown(JournalDiagnostic)
}

private enum CancellableTimeoutOutcome<T: Sendable>: Sendable {
    case value(T)
    case timedOut
}

/// Separate from `SolstoneCore.withTimeout` on purpose: `SolstoneCore.withTimeout` returns
/// without waiting for uncooperative operations and does not propagate outer task cancellation,
/// whereas subprocess probes need outer cancellation forwarded and child teardown drained before returning.
internal func withCancellableTimeout<T: Sendable>(
    seconds: Double,
    sleep: @escaping @Sendable (Duration) async throws -> Void = { try await Task.sleep(for: $0) },
    operation: @escaping @Sendable () async throws -> T
) async throws -> T {
    try Task.checkCancellation()
    do {
        let outcome = try await withThrowingTaskGroup(of: CancellableTimeoutOutcome<T>.self) { group in
            group.addTask {
                .value(try await operation())
            }
            group.addTask {
                try await sleep(.seconds(seconds))
                try Task.checkCancellation()
                return .timedOut
            }
            guard let first = try await group.next() else {
                throw CancellationError()
            }
            group.cancelAll()
            while (try? await group.next()) != nil {}
            return first
        }
        try Task.checkCancellation()
        switch outcome {
        case .value(let value):
            return value
        case .timedOut:
            throw TimeoutError(seconds: seconds)
        }
    } catch {
        if Task.isCancelled {
            throw CancellationError()
        }
        throw error
    }
}

public enum JournalHealthCheck {
    /// Clears `solstone journal health`'s 10 s supervisor-status receive budget plus local readiness checks.
    public static let defaultRunTimeout: TimeInterval = 12.0

    public static func run(
        journalBinary: URL,
        runner: SubprocessRunning = SubprocessRunner(),
        environment: [String: String]? = nil,
        timeout: TimeInterval = defaultRunTimeout
    ) async -> JournalHealthCheckResult {
        await run(
            journalBinary: journalBinary,
            runner: runner,
            environment: environment,
            timeout: timeout,
            sleep: { try await Task.sleep(for: $0) }
        )
    }

    internal static func run(
        journalBinary: URL,
        runner: SubprocessRunning,
        environment: [String: String]? = nil,
        timeout: TimeInterval = defaultRunTimeout,
        sleep: @escaping @Sendable (Duration) async throws -> Void
    ) async -> JournalHealthCheckResult {
        let output = LockedHealthOutput()
        do {
            let result = try await withCancellableTimeout(seconds: timeout, sleep: sleep) {
                try await runner.run(
                    executable: journalBinary,
                    arguments: ["journal", "health"],
                    environment: environment,
                    stdoutHandler: { data in output.append(data) },
                    stderrHandler: { data in output.append(data) }
                )
            }
            if result.exitCode == 0 {
                Logger.setup.info("solstone journal health: ok")
                return .healthy
            }
            let diagnostic = JournalDiagnostic(
                commandLabel: "solstone journal health",
                exitCode: result.exitCode,
                outputExcerpt: sanitizeJournalDiagnosticOutput(output.string)
            )
            Logger.setup.info("solstone journal health: stopped exit=\(result.exitCode, privacy: .public)")
            return .stopped(diagnostic)
        } catch is TimeoutError {
            return .unknown(JournalDiagnostic(
                commandLabel: "solstone journal health",
                timedOut: true,
                outputExcerpt: sanitizeJournalDiagnosticOutput(output.string)
            ))
        } catch {
            return .unknown(JournalDiagnostic(
                commandLabel: "solstone journal health",
                outputExcerpt: sanitizeJournalDiagnosticOutput(error.localizedDescription)
            ))
        }
    }

    public static func version(
        journalBinary: URL,
        runner: SubprocessRunning = SubprocessRunner(),
        environment: [String: String]? = nil,
        timeout: Duration? = .seconds(5)
    ) async -> String? {
        let output = LockedHealthOutput()
        do {
            let result = try await runner.run(
                executable: journalBinary,
                arguments: ["journal", "--version"],
                environment: environment,
                timeout: timeout,
                stdoutHandler: { data in output.append(data) },
                stderrHandler: { _ in }
            )
            guard result.exitCode == 0 else { return nil }
            return SolVersionParser.parse(output.string)
        } catch {
            return nil
        }
    }
}

internal func sanitizeJournalDiagnosticOutput(
    _ output: String?,
    homeDirectory: String = NSHomeDirectory(),
    limit: Int = 200
) -> String? {
    guard var value = output else { return nil }
    value = value.replacingOccurrences(of: homeDirectory, with: "~")
    value = value.components(separatedBy: .whitespacesAndNewlines)
        .filter { !$0.isEmpty }
        .joined(separator: " ")
    guard !value.isEmpty else { return nil }
    guard value.count > limit else { return value }
    let prefix = value.prefix(max(0, limit - 1))
    return "\(prefix)…"
}

private final class LockedHealthOutput: @unchecked Sendable {
    private let lock = NSLock()
    private var data = Data()

    var string: String {
        lock.withLock { String(data: data, encoding: .utf8) ?? "" }
    }

    func append(_ chunk: Data) {
        lock.withLock {
            data.append(chunk)
        }
    }
}
