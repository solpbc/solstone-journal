// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation
import JournalMarkKit
import JournalRuntime
import Observation
import os
import SolstoneCore

enum JournalPane: String, CaseIterable, Hashable, Identifiable {
    case home
    case journal
    case runState
    case devices
    case backup
    case startup
    case updates

    var id: String { rawValue }

    var title: String {
        switch self {
        case .home: return JournalCopy.windowModelHome()
        case .journal: return JournalCopy.windowModelLocation()
        case .runState: return JournalCopy.windowModelRunState()
        case .devices: return JournalCopy.windowModelDevices()
        case .backup: return JournalCopy.windowModelBackup()
        case .startup: return JournalCopy.windowModelStartup()
        case .updates: return JournalCopy.windowModelUpdates()
        }
    }

    var systemImage: String {
        switch self {
        case .home: return "house"
        case .journal: return "book.closed"
        case .runState: return "waveform.path.ecg"
        case .devices: return "iphone.gen3"
        case .backup: return "externaldrive"
        case .startup: return "power"
        case .updates: return "arrow.down.circle"
        }
    }
}

public enum JournalMarkPresentation: Sendable, Equatable {
    case generic
    case loading
    case unavailable
    case mark(JournalMark)
}

enum JournalRunDisplay: String, CaseIterable, Sendable {
    case starting
    case running
    case stopped
    case blocked
    case unknown

    var label: String {
        switch self {
        case .starting: return JournalCopy.windowModelStarting()
        case .running: return JournalCopy.windowModelRunning()
        case .stopped: return JournalCopy.windowModelStopped()
        case .blocked: return JournalCopy.windowModelBlocked()
        case .unknown: return JournalCopy.windowModelUnknown()
        }
    }

    static func derive(state: JournalSupervisorState, runtimeStatus: JournalRuntimeStatus) -> JournalRunDisplay {
        switch state {
        case .blocked:
            return .blocked
        case .materializing, .starting, .waitingForReadiness:
            return .starting
        case .terminating:
            return .stopped
        case .running:
            switch runtimeStatus {
            case .running:
                return .running
            case .restarting(_):
                return .starting
            case .stopped, .stoppedByUser:
                return .stopped
            case .unobserved, .setupNeeded, .unknown:
                return .unknown
            }
        case .failed:
            switch runtimeStatus {
            case .stopped, .stoppedByUser:
                return .stopped
            case .restarting(_):
                return .starting
            case .unobserved, .running, .setupNeeded, .unknown:
                return .unknown
            }
        case .idle:
            switch runtimeStatus {
            case .stopped, .stoppedByUser:
                return .stopped
            case .restarting(_):
                return .starting
            case .unobserved, .running, .setupNeeded, .unknown:
                return .unknown
            }
        }
    }
}

enum JournalHomeOffer: Equatable {
    case unconfigured
    case door
    case start
    case none
    case runState
}

enum JournalHealthDisplay: String, CaseIterable, Sendable {
    case healthy
    case stopped
    case unknown

    var label: String {
        switch self {
        case .healthy: return JournalCopy.windowModelHealthy()
        case .stopped: return JournalCopy.windowModelStopped()
        case .unknown: return JournalCopy.windowModelUnknown()
        }
    }
}

@MainActor
@Observable
final class JournalWindowModel {
    typealias IdentityFetch = @Sendable (String) async -> JournalIdentityRead
    typealias IdentityRetryPause = @Sendable () async throws -> Void
    typealias DiskUsageFetch = @Sendable (URL) async -> Int64?
    typealias HealthFetch = @Sendable (URL, [String: String]?) async -> JournalHealthCheckResult
    typealias VersionFetch = @Sendable (URL, [String: String]?) async -> String?
    typealias VersionExecutableURLProvider = @Sendable () -> URL?
    typealias AboutStringProvider = @Sendable () -> String
    typealias AboutArchProvider = @Sendable () -> String?
    typealias NowProvider = @Sendable () -> Date
    typealias IdentityMarkObserver = @MainActor @Sendable (JournalMark) -> Void

    @ObservationIgnored private let config: JournalAppConfig
    let supervisor: JournalSupervisor
    @ObservationIgnored private let checkLocalAccess: (@Sendable () async throws -> Void)?
    @ObservationIgnored private let browserLink: @Sendable (String) async throws -> URL
    @ObservationIgnored private let baseURL: String
    @ObservationIgnored private let fetchIdentity: IdentityFetch
    @ObservationIgnored private let identityRetryPause: IdentityRetryPause
    @ObservationIgnored private let fetchDiskUsage: DiskUsageFetch
    @ObservationIgnored private let fetchHealth: HealthFetch
    @ObservationIgnored private let fetchVersion: VersionFetch
    @ObservationIgnored private let versionExecutableURL: VersionExecutableURLProvider
    @ObservationIgnored private let aboutOSVersion: AboutStringProvider
    @ObservationIgnored private let aboutArch: AboutArchProvider
    @ObservationIgnored private let appBuild: String?
    @ObservationIgnored private let now: NowProvider
    @ObservationIgnored private let diskCacheDuration: TimeInterval
    @ObservationIgnored var onIdentityMark: IdentityMarkObserver?
    let devicesModel: JournalDevicesModel

    var selectedPane: JournalPane = .home
    var localAccessFailure: String?
    /// The last open didn't get a link from the journal. Cleared by the next open that does.
    var openFailure: String?
    var identityRead: JournalIdentityRead?
    var diskUsageBytes: Int64?
    var healthDisplay: JournalHealthDisplay = .unknown
    var journalVersion = "unknown"

    private struct DiskUsageCache {
        let rootPath: String
        let bytes: Int64
        let loadedAt: Date
    }

    private struct DiskUsageInFlight {
        let rootPath: String
        let generation: UInt64
        let task: Task<Void, Never>
    }

    private enum RunStateProbeUpdate: Sendable {
        case health(JournalHealthCheckResult)
        case version(String?)
    }

    @ObservationIgnored private var identityFetchTask: Task<Void, Never>?
    private var identityFetchCompleted = false
    private var identityLandingGeneration = 0
    @ObservationIgnored private var diskUsageCache: DiskUsageCache?
    @ObservationIgnored private var diskUsageInFlight: DiskUsageInFlight?
    @ObservationIgnored private var diskUsageGeneration: UInt64 = 0
    @ObservationIgnored private var runStateTask: Task<Void, Never>?
    @ObservationIgnored private var runStateGeneration: UInt64 = 0

    init(
        config: JournalAppConfig,
        supervisor: JournalSupervisor,
        baseURL: String = "http://127.0.0.1:5015",
        identitySession: URLSession = .shared,
        dataLoader: (@Sendable (URLRequest) async throws -> (Data, URLResponse))? = nil,
        checkLocalAccess: (@Sendable () async throws -> Void)? = nil,
        browserLink: @escaping @Sendable (String) async throws -> URL = { _ in throw LocalHTTPError.unavailable },
        fetchIdentity: IdentityFetch? = nil,
        identityRetryPause: @escaping IdentityRetryPause = { try await Task.sleep(for: .milliseconds(500)) },
        fetchDiskUsage: DiskUsageFetch? = nil,
        fetchHealth: HealthFetch? = nil,
        fetchVersion: VersionFetch? = nil,
        versionExecutableURL: @escaping VersionExecutableURLProvider = { JournalCommandLine.currentExecutableURL() },
        aboutOSVersion: @escaping AboutStringProvider = {
            SolstoneCoreAbout.numericOSVersion(ProcessInfo.processInfo.operatingSystemVersion)
        },
        aboutArch: @escaping AboutArchProvider = { SolstoneCoreAbout.nativeMacOSArch() },
        appBuild: String? = Bundle.main.infoDictionary?["CFBundleVersion"] as? String,
        devicesModel: JournalDevicesModel? = nil,
        onIdentityMark: IdentityMarkObserver? = nil,
        now: @escaping NowProvider = { Date() },
        diskCacheDuration: TimeInterval = 30
    ) {
        let defaultIdentityFetcher = JournalIdentityFetcher(session: identitySession, dataLoader: dataLoader)
        let trimmedBaseURL = baseURL.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        self.checkLocalAccess = checkLocalAccess
        self.browserLink = browserLink
        self.config = config
        self.supervisor = supervisor
        self.baseURL = trimmedBaseURL
        self.fetchIdentity = fetchIdentity ?? { baseURL in
            await defaultIdentityFetcher.fetch(baseURL: baseURL)
        }
        self.identityRetryPause = identityRetryPause
        self.fetchDiskUsage = fetchDiskUsage ?? { await JournalDiskUsage.calculateBytes(under: $0) }
        self.fetchHealth = fetchHealth ?? { binary, environment in
            await JournalHealthCheck.run(journalBinary: binary, environment: environment)
        }
        self.fetchVersion = fetchVersion ?? { binary, environment in
            await JournalHealthCheck.version(journalBinary: binary, environment: environment)
        }
        self.versionExecutableURL = versionExecutableURL
        self.aboutOSVersion = aboutOSVersion
        self.aboutArch = aboutArch
        self.appBuild = appBuild.flatMap { $0.isEmpty ? nil : $0 }
        self.now = now
        self.diskCacheDuration = diskCacheDuration
        self.onIdentityMark = onIdentityMark
        self.devicesModel = devicesModel ?? JournalDevicesModel(client: JournalDevicesClient(baseURL: trimmedBaseURL, dataLoader: dataLoader))
        self.devicesModel.markPresentation = markPresentation
    }

    var aboutBlock: String {
        SolstoneCoreAbout.displayLine(
            name: JournalCopy.windowModelJournal(),
            version: journalVersion == "unknown" ? nil : journalVersion,
            build: appBuild,
            os: "macos",
            osVersion: aboutOSVersion(),
            arch: aboutArch()
        )
    }

    var isConfigured: Bool {
        config.journalRoot != nil
    }

    var journalRoot: URL? {
        config.journalRoot
    }

    func resetDashboardPIN(for confirmedRoot: URL, using runner: any SubprocessRunning = SubprocessRunner()) async -> Bool {
        guard confirmedRoot == journalRoot, let executable = versionExecutableURL() else { return false }
        var environment = ProcessInfo.processInfo.environment
        environment["SOLSTONE_JOURNAL"] = confirmedRoot.path
        let result = try? await runner.run(
            executable: JournalCommandLine.commandLineURL(executableURL: executable),
            arguments: ["journal", "lock", "reset"],
            environment: environment,
            timeout: .seconds(30),
            stdoutHandler: { _ in },
            stderrHandler: { _ in }
        )
        return result?.exitCode == 0
    }

    var journalRootPath: String {
        config.journalRoot?.path ?? JournalCopy.windowModelNotSet()
    }

    var launchAtLoginEnabled: Bool {
        config.launchAtLoginEnabled
    }

    private(set) var launchAtLoginFailure: String?

    func noteLaunchAtLoginApplied() {
        launchAtLoginFailure = config.launchAtLoginFailureSentence
    }

    var runDisplay: JournalRunDisplay {
        JournalRunDisplay.derive(state: supervisor.state, runtimeStatus: supervisor.runtimeStatus)
    }

    var markPresentation: JournalMarkPresentation {
        guard isConfigured else { return .generic }
        guard localAccessFailure == nil else { return .unavailable }
        guard let identityRead else { return .loading }
        switch identityRead {
        case .mark(let mark): return .mark(mark)
        case .uncommitted: return .generic
        case .unavailable: return .unavailable
        }
    }

    var unconfiguredMessage: String? {
        isConfigured ? nil : JournalCopy.homeUnconfigured()
    }

    /// The runner's own reason for a stop it chose, shown above start. Other stop diagnostics carry
    /// raw command output and stay out of the window.
    var stoppedReason: String? {
        guard runDisplay == .stopped,
              case .stopped(let diagnostic) = supervisor.runtimeStatus,
              let excerpt = diagnostic.outputExcerpt,
              Self.ownerStopReasons.contains(excerpt) else { return nil }
        return excerpt
    }

    private static let ownerStopReasons: Set<String> = [
        UICopy.JOURNAL_CHILD_CONTAINMENT_UNRESOLVED,
        UICopy.JOURNAL_CHILD_BREAKER_TRIPPED,
        UICopy.JOURNAL_SPAWN_BLOCKED_LEGACY_SERVICE,
        UICopy.JOURNAL_SPAWN_SERVICE_CHECK_FAILED,
        UICopy.JOURNAL_SPAWN_BLOCKED_PORTS,
        UICopy.JOURNAL_SPAWN_PORT_CHECK_FAILED,
        UICopy.JOURNAL_SPAWN_PORT_HELD_ELSEWHERE,
    ]

    var homeOffer: JournalHomeOffer {
        guard isConfigured else { return .unconfigured }
        guard localAccessFailure == nil else { return .runState }
        switch runDisplay {
        case .running:
            return .door
        case .stopped:
            return .start
        case .starting:
            return .none
        case .blocked, .unknown:
            return .runState
        }
    }

    @discardableResult
    func openJournal(using openURL: @escaping @MainActor (URL) -> Bool) -> Task<Void, Never> {
        openBrowser(path: "/", using: openURL)
    }

    @discardableResult
    func openBackup(using openURL: @escaping @MainActor (URL) -> Bool) -> Task<Void, Never> {
        openBrowser(path: "/app/backup", using: openURL)
    }

    /// Opens a one-time link from the checked journal. There is no plain-address fallback: a journal
    /// with local access closed answers a plain address with its landing page.
    private func openBrowser(path: String, using openURL: @escaping @MainActor (URL) -> Bool) -> Task<Void, Never> {
        Task { @MainActor in
            do {
                let link = try await browserLink(path)
                if openURL(link) {
                    openFailure = nil
                    localAccessFailure = nil
                } else {
                    Logger.journalApp.error("failed to open the journal at \(path, privacy: .public) in the browser")
                    openFailure = LocalHTTPError.linkFailed.localizedDescription
                    localAccessFailure = nil
                }
            } catch LocalHTTPError.linkFailed {
                openFailure = LocalHTTPError.linkFailed.localizedDescription
                localAccessFailure = nil
            } catch {
                openFailure = nil
                localAccessFailure = (error as? LocalHTTPError)?.localizedDescription ?? JournalCopy.connectionUnavailable()
                identityRead = .unavailable
            }
        }
    }

    var diskUsageValue: String {
        guard let diskUsageBytes else { return JournalCopy.windowModelUnknown() }
        return ByteCountFormatter.string(fromByteCount: diskUsageBytes, countStyle: .file).latinDigits
    }

    func prepareForWindowOpen() {
        selectedPane = .home
        identityFetchCompleted = false
        if identityRead == .unavailable {
            identityRead = nil
        }
        devicesModel.markPresentation = markPresentation
        devicesModel.resetTransientState()
    }

    func loadForWindowOpen() async {
        guard isConfigured, supervisor.state == .running else { return }
        await fetchIdentityIfNeeded()
    }

    /// Forgets any identity read from before the first run finished. The caller then reads the
    /// journal's identity again, which reports a committed mark through `onIdentityMark`.
    func applyFirstRunLanding() {
        identityLandingGeneration += 1
        identityFetchCompleted = false
        identityRead = isConfigured ? nil : .uncommitted
        devicesModel.markPresentation = markPresentation
        devicesModel.resetLocalNetworkState()
        invalidateDiskUsage(clearingDisplayedBytes: true)
    }

    func cancelBackgroundWork() {
        cancelDiskUsageLoad()
        cancelRunStateRefresh()
    }

    func handlePaneOpen(_ pane: JournalPane) {
        _ = openPane(pane)
    }

    @discardableResult
    func openPane(_ pane: JournalPane) -> Task<Void, Never>? {
        if pane != .runState {
            cancelRunStateRefresh()
        }
        switch pane {
        case .journal:
            return Task { await loadDiskUsageIfNeeded() }
        case .runState:
            return startRunStateRefresh()
        case .devices:
            return Task { await devicesModel.loadDevices() }
        case .home, .backup, .startup, .updates:
            return nil
        }
    }

    func fetchIdentityIfNeeded() async {
        if let checkLocalAccess {
            do { try await checkLocalAccess(); localAccessFailure = nil }
            catch {
                localAccessFailure = (error as? LocalHTTPError)?.localizedDescription ?? JournalCopy.connectionUnavailable()
                identityRead = .unavailable
                devicesModel.markPresentation = .unavailable
                return
            }
        }
        guard !identityFetchCompleted else { return }
        while let identityFetchTask {
            await identityFetchTask.value
            guard !identityFetchCompleted, identityRead == nil else { return }
        }
        let generation = identityLandingGeneration
        let task = Task { @MainActor in
            defer { identityFetchTask = nil }
            for attempt in 0..<3 {
                let read = await fetchIdentity(baseURL)
                guard generation == identityLandingGeneration else { return }
                if read == .unavailable, attempt < 2 {
                    do {
                        try await identityRetryPause()
                    } catch {
                        return
                    }
                    guard generation == identityLandingGeneration else { return }
                    continue
                }
                identityRead = read
                identityFetchCompleted = read != .unavailable
                devicesModel.markPresentation = markPresentation
                if case .mark(let mark) = read, let validatedMark = JournalMark.validate(mark) {
                    onIdentityMark?(validatedMark)
                }
                return
            }
        }
        identityFetchTask = task
        await task.value
    }

    func setLaunchAtLoginEnabled(_ enabled: Bool) {
        _ = config.setLaunchAtLoginEnabled(enabled)
        launchAtLoginFailure = config.launchAtLoginFailureSentence
    }

    func startJournal() {
        guard let root = config.journalRoot else { return }
        cancelRunStateRefresh()
        openFailure = nil
        localAccessFailure = nil
        Task {
            _ = await supervisor.start(journalRoot: root)
            await refreshRunState()
        }
    }

    func stopJournal() {
        cancelRunStateRefresh()
        openFailure = nil
        localAccessFailure = nil
        Task {
            _ = await supervisor.stop()
            await refreshRunState()
        }
    }

    func restartJournal() {
        cancelRunStateRefresh()
        openFailure = nil
        localAccessFailure = nil
        Task {
            _ = await supervisor.restart()
            await refreshRunState()
        }
    }

    func loadDiskUsageIfNeeded() async {
        guard let root = config.journalRoot else {
            invalidateDiskUsage(clearingDisplayedBytes: true)
            return
        }
        let rootPath = root.standardizedFileURL.path

        if let cache = diskUsageCache, cache.rootPath != rootPath {
            diskUsageCache = nil
            diskUsageBytes = nil
        }
        if let inFlight = diskUsageInFlight, inFlight.rootPath != rootPath {
            cancelDiskUsageLoad()
            diskUsageBytes = nil
        }

        if let cache = diskUsageCache, cache.rootPath == rootPath {
            let elapsed = now().timeIntervalSince(cache.loadedAt)
            if elapsed >= 0 && elapsed < diskCacheDuration {
                if diskUsageBytes != cache.bytes {
                    diskUsageBytes = cache.bytes
                }
                return
            }
            diskUsageCache = nil
        }

        if let inFlight = diskUsageInFlight, inFlight.rootPath == rootPath {
            await inFlight.task.value
            return
        }

        diskUsageGeneration &+= 1
        let generation = diskUsageGeneration
        let fetchDiskUsage = self.fetchDiskUsage
        let task = Task { @MainActor in
            defer {
                if self.diskUsageInFlight?.generation == generation {
                    self.diskUsageInFlight = nil
                }
            }
            let bytes = await fetchDiskUsage(root)
            guard !Task.isCancelled,
                  generation == self.diskUsageGeneration,
                  self.config.journalRoot?.standardizedFileURL.path == rootPath else {
                return
            }
            guard let bytes else {
                self.diskUsageBytes = nil
                self.diskUsageCache = nil
                return
            }
            self.diskUsageBytes = bytes
            self.diskUsageCache = DiskUsageCache(rootPath: rootPath, bytes: bytes, loadedAt: self.now())
        }
        diskUsageInFlight = DiskUsageInFlight(rootPath: rootPath, generation: generation, task: task)
        await task.value
    }

    func invalidateDiskUsage(clearingDisplayedBytes: Bool = false) {
        cancelDiskUsageLoad()
        diskUsageCache = nil
        if clearingDisplayedBytes {
            diskUsageBytes = nil
        }
    }

    private func cancelDiskUsageLoad() {
        diskUsageGeneration &+= 1
        diskUsageInFlight?.task.cancel()
        diskUsageInFlight = nil
    }

    func cancelRunStateRefresh() {
        runStateGeneration &+= 1
        runStateTask?.cancel()
        runStateTask = nil
    }

    func refreshRunState() async {
        guard !Task.isCancelled else { return }
        let task = startRunStateRefresh()
        await withTaskCancellationHandler {
            await task.value
        } onCancel: {
            task.cancel()
        }
    }

    private func startRunStateRefresh() -> Task<Void, Never> {
        runStateGeneration &+= 1
        let generation = runStateGeneration
        runStateTask?.cancel()

        let healthBinary = supervisor.journalBinaryURL
        let healthEnvironment = supervisor.journalRuntimeEnvironment
        let versionCommandURL = versionExecutableURL().map {
            JournalCommandLine.commandLineURL(executableURL: $0)
        }
        let fetchHealth = self.fetchHealth
        let fetchVersion = self.fetchVersion

        let task = Task { @MainActor in
            defer {
                if self.runStateGeneration == generation {
                    self.runStateTask = nil
                }
            }
            guard !Task.isCancelled, self.runStateGeneration == generation else { return }

            if healthBinary == nil {
                self.healthDisplay = .unknown
            }
            if versionCommandURL == nil {
                self.journalVersion = "unknown"
            }
            guard healthBinary != nil || versionCommandURL != nil else { return }

            await withTaskGroup(of: RunStateProbeUpdate.self) { group in
                if let healthBinary {
                    group.addTask {
                        .health(await fetchHealth(healthBinary, healthEnvironment))
                    }
                }
                if let versionCommandURL {
                    group.addTask {
                        .version(await fetchVersion(versionCommandURL, nil))
                    }
                }
                for await update in group {
                    guard !Task.isCancelled, self.runStateGeneration == generation else {
                        group.cancelAll()
                        break
                    }
                    switch update {
                    case .health(let result):
                        switch result {
                        case .healthy:
                            self.healthDisplay = .healthy
                        case .stopped:
                            self.healthDisplay = .stopped
                        case .unknown:
                            self.healthDisplay = .unknown
                        }
                    case .version(let version):
                        self.journalVersion = version ?? "unknown"
                    }
                }
            }
        }
        runStateTask = task
        return task
    }
}
