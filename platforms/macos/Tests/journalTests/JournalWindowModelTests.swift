// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation
import JournalMarkKit
import JournalRuntime
import JournalRuntimeTestSupport
import MacTestSupport
import os
import ServiceManagement
import Testing
import UpdateKit
@testable import journal

@MainActor
@Suite("JournalWindowModel")
struct JournalWindowModelTests {
    @Test func showInFinderRevealsBoundRootAndIgnoresMissingRoot() throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let root = try #require(fixture.config.journalRoot)
        let model = makeModel(config: fixture.config, supervisor: try makeSupervisor())
        let updates = UpdateController(
            log: Logger.updates,
            errorDomain: "journal.window-model-tests",
            defaults: fixture.defaults
        ) { _, _ in WindowModelNoopUpdater() }
        let revealed = OpenURLCapture()
        let window = JournalSettingsWindow(
            model: model,
            updateController: updates,
            revealInFinder: { revealed.append($0) }
        )

        #expect(AXContract.enumerableIDs.contains(AXID.Journal.Pane.showInFinder))
        #expect(model.journalRoot == root)
        window.showJournalInFinder()
        #expect(revealed.urls == [root])

        fixture.config.journalRoot = nil
        #expect(model.journalRoot == nil)
        window.showJournalInFinder()
        #expect(revealed.urls == [root])
    }

    @Test func dashboardPINResetUsesTheBundledCommandAndConfirmedJournal() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let root = try #require(fixture.config.journalRoot)
        let executable = URL(fileURLWithPath: "/fixture/Journal.app/Contents/MacOS/journal")
        let runner = FakeSubprocessRunner()
        let model = makeModel(config: fixture.config, supervisor: try makeSupervisor(), versionExecutableURL: { executable })
        let stale = await model.resetDashboardPIN(for: root.appendingPathComponent("other"), using: runner)
        #expect(!stale)
        #expect(runner.invocations.isEmpty)
        let cleared = await model.resetDashboardPIN(for: root, using: runner)
        #expect(cleared)
        let call = try #require(runner.invocations.first)
        #expect(call.executable == JournalCommandLine.commandLineURL(executableURL: executable))
        #expect(call.arguments == ["journal", "lock", "reset"])
        #expect(call.environment?["SOLSTONE_JOURNAL"] == root.path)
        runner.enqueue("lock", .success(exitCode: 74))
        let failed = await model.resetDashboardPIN(for: root, using: runner)
        #expect(!failed)
    }

    @Test func aDifferentJournalCannotSupplyTheMarkOrHomeDoor() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let counter = IdentityCounter(read: .mark(.uiTestSample))
        let model = JournalWindowModel(
            config: fixture.config, supervisor: try makeSupervisor(),
            checkLocalAccess: { throw LocalHTTPError.wrongJournal },
            fetchIdentity: { _ in await counter.fetch() }
        )
        await model.fetchIdentityIfNeeded()
        #expect(await counter.count == 0)
        #expect(model.markPresentation == .unavailable)
        #expect(model.devicesModel.markPresentation == .unavailable)
        #expect(model.homeOffer == .runState)
        #expect(model.localAccessFailure != nil)
    }

    @Test func windowOpenWaitsForReadinessAndThenShowsTheMarkInBothPanes() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = try makeSupervisor()
        let counter = IdentityCounter(read: .mark(.uiTestSample))
        let model = makeModel(config: fixture.config, supervisor: supervisor,
                              fetchIdentity: { _ in await counter.fetch() })

        model.prepareForWindowOpen()
        await model.loadForWindowOpen()
        #expect(await counter.count == 0)
        #expect(model.markPresentation == .loading)
        #expect(model.devicesModel.markPresentation == .loading)

        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        await model.loadForWindowOpen()
        #expect(model.markPresentation == .mark(.uiTestSample))
        #expect(model.devicesModel.markPresentation == .mark(.uiTestSample))
    }

    @Test func failedStartupReadCanRecoverAtReadinessWithoutReopening() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = try makeSupervisor()
        let reads = IdentitySequence(reads: [.unavailable, .unavailable, .unavailable, .mark(.uiTestSample)])
        let capture = IdentityMarkCapture()
        let model = makeModel(config: fixture.config, supervisor: supervisor,
                              fetchIdentity: { _ in await reads.fetch() },
                              onIdentityMark: { capture.append($0) })

        model.prepareForWindowOpen()
        await model.fetchIdentityIfNeeded()
        #expect(model.markPresentation == .unavailable)
        #expect(await reads.count == 3)

        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        await model.loadForWindowOpen()
        #expect(model.markPresentation == .mark(.uiTestSample))
        #expect(model.devicesModel.markPresentation == .mark(.uiTestSample))
        #expect(capture.snapshot() == [.uiTestSample])
    }

    @Test func missingFirstRunMarkRetriesAndUpdatesHomeAndDevices() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = try makeSupervisor()
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        let reads = IdentitySequence(reads: [.unavailable, .mark(.uiTestSample)])
        let capture = IdentityMarkCapture()
        let model = makeModel(config: fixture.config, supervisor: supervisor,
                              fetchIdentity: { _ in await reads.fetch() },
                              onIdentityMark: { capture.append($0) })

        model.applyFirstRunLanding()
        #expect(model.markPresentation == .loading)
        #expect(model.devicesModel.markPresentation == .loading)
        await model.loadForWindowOpen()
        await model.loadForWindowOpen()

        #expect(await reads.count == 2)
        #expect(model.markPresentation == .mark(.uiTestSample))
        #expect(model.devicesModel.markPresentation == .mark(.uiTestSample))
        #expect(capture.snapshot() == [.uiTestSample])
    }

    @Test func concurrentLoadsShareOneFetchAndDoNotReplaceTheMarkWhileWaiting() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let fetch = PausedIdentityFetch()
        let model = makeModel(config: fixture.config, fetchIdentity: { _ in await fetch.fetch() })
        let first = Task { await model.fetchIdentityIfNeeded() }
        await fetch.waitUntilStarted()
        let second = Task { await model.fetchIdentityIfNeeded() }
        #expect(model.markPresentation == .loading)
        #expect(model.devicesModel.markPresentation == .loading)
        await fetch.resume(with: .mark(.uiTestSample))
        await first.value
        await second.value

        #expect(await fetch.count == 1)
        #expect(model.markPresentation == .mark(.uiTestSample))
        #expect(model.devicesModel.markPresentation == .mark(.uiTestSample))
    }

    @Test func missingLandingMarkDuringAFetchStillGetsANewRead() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let fetch = PausedIdentityFetch()
        let recovery = IdentityCounter(read: .mark(.uiTestSample))
        let model = makeModel(config: fixture.config, fetchIdentity: { _ in
            if await fetch.count == 0 { return await fetch.fetch() }
            return await recovery.fetch()
        })
        let loading = Task { await model.fetchIdentityIfNeeded() }
        await fetch.waitUntilStarted()
        model.applyFirstRunLanding()
        var landingLoad: Task<Void, Never>?
        await withCheckedContinuation { (started: CheckedContinuation<Void, Never>) in
            landingLoad = Task {
                started.resume()
                await model.fetchIdentityIfNeeded()
            }
        }
        var concurrentLoad: Task<Void, Never>?
        await withCheckedContinuation { (started: CheckedContinuation<Void, Never>) in
            concurrentLoad = Task {
                started.resume()
                await model.fetchIdentityIfNeeded()
            }
        }
        await fetch.resume(with: .unavailable)
        await loading.value
        try await #require(landingLoad).value
        try await #require(concurrentLoad).value

        #expect(await recovery.count == 1)
        #expect(model.markPresentation == .mark(.uiTestSample))
        #expect(model.devicesModel.markPresentation == .mark(.uiTestSample))
    }

    @Test func identityFetchRunsOncePerWindowOpenAndDoesNotPoll() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let counter = IdentityCounter(read: .mark(.uiTestSample))
        let supervisor = try makeSupervisor()
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        let model = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchIdentity: { _ in await counter.fetch() }
        )

        model.prepareForWindowOpen()
        await model.loadForWindowOpen()
        await model.loadForWindowOpen()

        #expect(await counter.count == 1)
        #expect(model.markPresentation == .mark(.uiTestSample))

        model.prepareForWindowOpen()
        await model.loadForWindowOpen()
        #expect(await counter.count == 2)
    }

    @Test func malformedIdentityResponseReturnsUnavailable() async throws {
        let store = ObserverURLProtocolStore()
        store.enqueue(body: ##"{"committed":true,"mark":{"icon1":{"name":"bad","color":{"hex":"#abc"},"rot":12,"svg":""},"icon2":{"name":"bad","color":{"hex":"#abc"},"rot":12,"svg":""},"words":["only"]}}"##)
        let session = URLSession(configuration: observerURLProtocolConfiguration(store: store))
        let fetcher = JournalIdentityFetcher(session: session)
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let model = makeModel(
            config: fixture.config,
            fetchIdentity: { baseURL in await fetcher.fetch(baseURL: baseURL) }
        )

        await model.fetchIdentityIfNeeded()

        #expect(model.markPresentation == .unavailable)
    }

    @Test func onIdentityMarkFiresAfterSuccessfulFetch() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let capture = IdentityMarkCapture()
        let model = makeModel(
            config: fixture.config,
            fetchIdentity: { _ in .mark(.uiTestSample) },
            onIdentityMark: { mark in capture.append(mark) }
        )

        await model.fetchIdentityIfNeeded()

        #expect(capture.snapshot() == [.uiTestSample])
    }

    @Test func onIdentityMarkDoesNotFireForUnavailableFetch() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let capture = IdentityMarkCapture()
        let model = makeModel(
            config: fixture.config,
            fetchIdentity: { _ in .unavailable },
            onIdentityMark: { mark in capture.append(mark) }
        )

        await model.fetchIdentityIfNeeded()

        #expect(capture.snapshot().isEmpty)
    }

    @Test func markPresentationDerivesCorrectlyFromConfigAndRead() async throws {
        let unconfigured = makeUnconfiguredFixture()
        defer { unconfigured.clear() }
        let unconfModel = makeModel(config: unconfigured.config)
        #expect(unconfModel.markPresentation == .generic)

        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }

        let notFetched = makeModel(config: fixture.config)
        #expect(notFetched.markPresentation == .loading)
        #expect(notFetched.devicesModel.markPresentation == .loading)

        let marked = makeModel(
            config: fixture.config,
            fetchIdentity: { _ in .mark(.uiTestSample) }
        )
        await marked.fetchIdentityIfNeeded()
        #expect(marked.markPresentation == .mark(.uiTestSample))

        let uncommitted = makeModel(
            config: fixture.config,
            fetchIdentity: { _ in .uncommitted }
        )
        await uncommitted.fetchIdentityIfNeeded()
        #expect(uncommitted.markPresentation == .generic)

        let unavailable = makeModel(
            config: fixture.config,
            fetchIdentity: { _ in .unavailable }
        )
        await unavailable.fetchIdentityIfNeeded()
        #expect(unavailable.markPresentation == .unavailable)
    }

    @Test func runDisplayFailsClosedForLesserStates() {
        let diagnostic = JournalDiagnostic(commandLabel: "journal", outputExcerpt: "no")

        #expect(JournalRunDisplay.derive(state: .running, runtimeStatus: .running) == .running)
        #expect(JournalRunDisplay.derive(state: .running, runtimeStatus: .stopped(diagnostic)) == .stopped)
        #expect(JournalRunDisplay.derive(state: .running, runtimeStatus: .restarting(generation: nil)) == .starting)
        #expect(JournalRunDisplay.derive(state: .running, runtimeStatus: .restarting(generation: 7)) == .starting)
        #expect(JournalRunDisplay.derive(state: .running, runtimeStatus: .unobserved) == .unknown)
        #expect(JournalRunDisplay.derive(state: .starting, runtimeStatus: .running) == .starting)
        #expect(JournalRunDisplay.derive(state: .waitingForReadiness, runtimeStatus: .running) == .starting)
        #expect(JournalRunDisplay.derive(state: .blocked(diagnostic), runtimeStatus: .running) == .blocked)
        #expect(JournalRunDisplay.derive(state: .failed(diagnostic), runtimeStatus: .running) == .unknown)
        #expect(JournalRunDisplay.derive(state: .idle, runtimeStatus: .running) == .unknown)
    }

    @Test func postReadyStoppedStatusDropsDisplayOutOfRunning() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(supervisor)
        let model = makeModel(config: fixture.config, supervisor: supervisor)
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        supervisor.applyRuntimeStatus(.running)
        #expect(model.runDisplay == .running)
        #expect(model.homeOffer == .door)

        let diagnostic = JournalDiagnostic(commandLabel: "journal", outputExcerpt: "exit")
        supervisor.applyRuntimeStatus(.stopped(diagnostic))

        #expect(model.runDisplay == .stopped)
        #expect(model.homeOffer == .start)
    }

    @Test func stoppedReasonShowsOnlyTheRunnersOwnStopReasons() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(supervisor)
        let model = makeModel(config: fixture.config, supervisor: supervisor)
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        supervisor.applyRuntimeStatus(.running)
        #expect(model.stoppedReason == nil)

        for reason in [
            UICopy.JOURNAL_CHILD_CONTAINMENT_UNRESOLVED,
            UICopy.JOURNAL_CHILD_BREAKER_TRIPPED,
            UICopy.JOURNAL_SPAWN_BLOCKED_LEGACY_SERVICE,
            UICopy.JOURNAL_SPAWN_SERVICE_CHECK_FAILED,
            UICopy.JOURNAL_SPAWN_BLOCKED_PORTS,
            UICopy.JOURNAL_SPAWN_PORT_CHECK_FAILED,
        ] {
            supervisor.applyRuntimeStatus(.stopped(JournalDiagnostic(commandLabel: "solstone journal start --hosted-parent", outputExcerpt: reason)))
            #expect(model.homeOffer == .start)
            #expect(model.stoppedReason == reason)
        }

        supervisor.applyRuntimeStatus(.stopped(JournalDiagnostic(commandLabel: "journal", outputExcerpt: "raw command output")))
        #expect(model.stoppedReason == nil)

        supervisor.applyRuntimeStatus(.stoppedByUser)
        #expect(model.stoppedReason == nil)
    }

    @Test func homeOfferFollowsConfiguredRunDisplay() async throws {
        let unconfigured = makeUnconfiguredFixture()
        defer { unconfigured.clear() }
        #expect(makeModel(config: unconfigured.config).homeOffer == .unconfigured)

        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }

        #expect(makeModel(config: fixture.config).homeOffer == .runState)

        let stoppedSupervisor = JournalSupervisor()
        stoppedSupervisor.applyRuntimeStatus(.stoppedByUser)
        #expect(makeModel(config: fixture.config, supervisor: stoppedSupervisor).homeOffer == .start)

        let startingSupervisor = JournalSupervisor()
        startingSupervisor.applyRuntimeStatus(.restarting(generation: nil))
        #expect(makeModel(config: fixture.config, supervisor: startingSupervisor).homeOffer == .none)

        let runningSupervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(runningSupervisor)
        let runningModel = makeModel(config: fixture.config, supervisor: runningSupervisor)
        _ = await runningSupervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        runningSupervisor.applyRuntimeStatus(.running)
        #expect(runningModel.homeOffer == .door)

        let diagnostic = JournalDiagnostic(commandLabel: "gate", outputExcerpt: "port busy")
        let blockage = SingleSupervisorGateBlockage.portConflict(diagnostic)
        let blockedSupervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: MockSupervisedChildRunner(startError: SupervisedJournalRunnerError.gateBlocked(blockage)),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(blockedSupervisor)
        _ = await blockedSupervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        #expect(makeModel(config: fixture.config, supervisor: blockedSupervisor).homeOffer == .runState)
    }

    @Test func openingAsksTheJournalForALinkToThePathAndOpensItUnchanged() async {
        let fixture = makeUnconfiguredFixture()
        defer { fixture.clear() }
        let links = LinkRequests()
        let model = makeModel(config: fixture.config, browserLink: { path in
            await links.record(path)
            return URL(string: "http://localhost:15415/?auth=one-time")!
        })
        let capture = OpenURLCapture()
        await model.openJournal(using: { capture.append($0); return true }).value
        await model.openBackup(using: { capture.append($0); return true }).value
        #expect(await links.paths == ["/", "/app/backup"])
        #expect(capture.absoluteStrings == ["http://localhost:15415/?auth=one-time", "http://localhost:15415/?auth=one-time"])
        #expect(model.openFailure == nil)
    }

    @Test func aFailedLinkOpensNothingAndSaysSoWithoutHidingTheJournal() async {
        let fixture = makeUnconfiguredFixture()
        defer { fixture.clear() }
        let model = makeModel(config: fixture.config, browserLink: { _ in throw LocalHTTPError.linkFailed })
        let capture = OpenURLCapture()
        await model.openJournal(using: { capture.append($0); return true }).value
        #expect(capture.urls.isEmpty)
        #expect(model.openFailure == LocalHTTPError.linkFailed.localizedDescription)
        #expect(model.localAccessFailure == nil)
    }

    @Test func aWrongJournalAtOpenKeepsTheExistingRefusal() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let model = makeModel(config: fixture.config, browserLink: { _ in throw LocalHTTPError.wrongJournal })
        let capture = OpenURLCapture()
        await model.openBackup(using: { capture.append($0); return true }).value
        #expect(capture.urls.isEmpty)
        #expect(model.localAccessFailure == LocalHTTPError.wrongJournal.localizedDescription)
        #expect(model.markPresentation == .unavailable)
    }

    @Test func rejectedBrowserOpenAndNonLocalErrorUseOwnerCopy() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let model = makeModel(config: fixture.config, browserLink: { _ in URL(string: "http://localhost:15415/?auth=one-time")! })
        await model.openBackup(using: { _ in false }).value
        #expect(model.openFailure == LocalHTTPError.linkFailed.localizedDescription)

        let failing = makeModel(
            config: fixture.config,
            browserLink: { _ in throw NSError(domain: "journal.test", code: 9, userInfo: [NSLocalizedDescriptionKey: "raw-sentinel"]) }
        )
        await failing.openJournal(using: { _ in true }).value
        #expect(failing.localAccessFailure == JournalCopy.connectionUnavailable())
        #expect(failing.localAccessFailure?.contains("raw-sentinel") != true)
    }

    @Test func identityChecksNeverMakeALink() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let links = LinkRequests()
        let model = JournalWindowModel(
            config: fixture.config, supervisor: try makeSupervisor(),
            checkLocalAccess: {},
            browserLink: { path in await links.record(path); return URL(string: "http://localhost:1/?auth=x")! },
            fetchIdentity: { _ in .mark(.uiTestSample) }
        )
        for _ in 0..<40 {
            model.prepareForWindowOpen()
            await model.fetchIdentityIfNeeded()
        }
        #expect(await links.paths.isEmpty)
        #expect(model.markPresentation == .mark(.uiTestSample))
    }

    @Test func bundledVersionProbeRunsBeforeStartAndHealthUsesTheActiveRuntime() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let runtime = try makeRuntime()
        let supervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(runtime)),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(supervisor)
        let executableURL = URL(fileURLWithPath: "/Applications/Journal.app/Contents/MacOS/journal")
        let expectedCommandURL = JournalCommandLine.commandLineURL(executableURL: executableURL)
        let model = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { binary, environment in
                #expect(binary == runtime.layout.solstoneBinary)
                #expect(environment == runtime.environment)
                return .healthy
            },
            fetchVersion: { binary, environment in
                #expect(binary == expectedCommandURL)
                #expect(environment == nil)
                return "1.2.3"
            },
            versionExecutableURL: { executableURL },
            aboutOSVersion: { "15.6" },
            aboutArch: { nil },
            appBuild: "67"
        )

        await model.refreshRunState()
        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "1.2.3")
        #expect(model.aboutBlock == "journal 1.2.3 (67) · macos 15.6")

        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        await model.refreshRunState()

        #expect(model.healthDisplay == .healthy)
        #expect(model.journalVersion == "1.2.3")
    }

    @Test func stopJournalRefreshesHealthAndVersionRowsToUnknown() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(supervisor)
        let model = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { _, _ in .healthy },
            fetchVersion: { _, _ in "1.2.3" }
        )
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        await model.refreshRunState()
        #expect(model.healthDisplay == .healthy)
        #expect(model.journalVersion == "1.2.3")

        model.stopJournal()
        let deadline = ContinuousClock.now.advanced(by: .seconds(1))
        while ContinuousClock.now < deadline,
              !(model.healthDisplay == .unknown) {
            try await Task.sleep(for: .milliseconds(10))
        }

        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "1.2.3")
    }

    @Test func unconfiguredLaunchDoesNotStartSupervisorWork() async throws {
        let fixture = makeUnconfiguredFixture()
        defer { fixture.clear() }
        let gate = MockSingleSupervisorGate()
        let supervisor = JournalSupervisor(
            gate: gate,
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        let appModel = JournalAppModel(config: fixture.config, supervisor: supervisor)

        appModel.launch()
        try await Task.sleep(for: .milliseconds(25))

        #expect(gate.prepareCalls == 0)
        #expect(appModel.windowModel.unconfiguredMessage == "nothing here yet. creating your journal comes next.")
    }

    @Test func launchAtLoginToggleUsesConfig() {
        let fixture = makeUnconfiguredFixture()
        defer { fixture.clear() }
        let model = makeModel(config: fixture.config)

        model.setLaunchAtLoginEnabled(false)
        #expect(!model.launchAtLoginEnabled)

        model.setLaunchAtLoginEnabled(true)
        #expect(model.launchAtLoginEnabled)
    }

    @Test func refreshRunStateRunsHealthAndVersionConcurrentlyAndPublishesEachOnCompletion() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = try makeSupervisor()
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        let executableURL = URL(fileURLWithPath: "/Applications/Journal.app/Contents/MacOS/journal")

        // Direction 1: both start concurrently; version finishes while health is still suspended.
        let health1 = PausedRunStateProbe<JournalHealthCheckResult>()
        let version1 = PausedRunStateProbe<String?>()
        let model1 = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { _, _ in await health1.run() },
            fetchVersion: { _, _ in await version1.run() },
            versionExecutableURL: { executableURL }
        )
        let refresh1 = Task { await model1.refreshRunState() }
        await health1.waitUntilStarted(callNumber: 1)
        await version1.waitUntilStarted(callNumber: 1)
        #expect(model1.journalVersion == "unknown")
        #expect(model1.healthDisplay == .unknown)

        await version1.resume(callNumber: 1, with: "2.0.107")
        while model1.journalVersion != "2.0.107" { await Task.yield() }
        #expect(model1.journalVersion == "2.0.107")
        #expect(model1.healthDisplay == .unknown)

        await health1.resume(callNumber: 1, with: .healthy)
        await refresh1.value
        #expect(model1.healthDisplay == .healthy)

        // Direction 2 (reverse twin): health finishes while version is still suspended.
        let health2 = PausedRunStateProbe<JournalHealthCheckResult>()
        let version2 = PausedRunStateProbe<String?>()
        let model2 = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { _, _ in await health2.run() },
            fetchVersion: { _, _ in await version2.run() },
            versionExecutableURL: { executableURL }
        )
        let refresh2 = Task { await model2.refreshRunState() }
        await health2.waitUntilStarted(callNumber: 1)
        await version2.waitUntilStarted(callNumber: 1)

        await health2.resume(callNumber: 1, with: .healthy)
        while model2.healthDisplay != .healthy { await Task.yield() }
        #expect(model2.healthDisplay == .healthy)
        #expect(model2.journalVersion == "unknown")

        await version2.resume(callNumber: 1, with: "2.0.108")
        await refresh2.value
        #expect(model2.journalVersion == "2.0.108")
    }

    @Test func refreshRunStateSupersedesAcrossThreeGenerationsAndCancelsBothProbes() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = try makeSupervisor()
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        let executableURL = URL(fileURLWithPath: "/Applications/Journal.app/Contents/MacOS/journal")
        let health = PausedRunStateProbe<JournalHealthCheckResult>()
        let version = PausedRunStateProbe<String?>()
        let model = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { _, _ in await health.run() },
            fetchVersion: { _, _ in await version.run() },
            versionExecutableURL: { executableURL }
        )

        // Gen 1 suspends both probes.
        let gen1 = Task { await model.refreshRunState() }
        await health.waitUntilStarted(callNumber: 1)
        await version.waitUntilStarted(callNumber: 1)

        // Gen 2 supersedes and cancels BOTH gen 1 probes.
        let gen2 = Task { await model.refreshRunState() }
        await health.waitUntilCancelled(callNumber: 1)
        await version.waitUntilCancelled(callNumber: 1)
        await health.waitUntilStarted(callNumber: 2)
        await version.waitUntilStarted(callNumber: 2)

        // Gen 1 resolves with stale values and exits while gen 2 is still suspended;
        // gen 1's defer must NOT overwrite state or clear gen 2's runStateTask handle.
        await health.resume(callNumber: 1, with: .stopped(JournalDiagnostic(commandLabel: "health")))
        await version.resume(callNumber: 1, with: "1.0.0")
        await gen1.value
        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "unknown")

        // Gen 3 must still cancel BOTH gen 2 probes.
        let gen3 = Task { await model.refreshRunState() }
        await health.waitUntilCancelled(callNumber: 2)
        await version.waitUntilCancelled(callNumber: 2)
        await health.waitUntilStarted(callNumber: 3)
        await version.waitUntilStarted(callNumber: 3)

        await health.resume(callNumber: 2, with: .stopped(JournalDiagnostic(commandLabel: "health")))
        await version.resume(callNumber: 2, with: "2.0.0")
        await gen2.value

        await health.resume(callNumber: 3, with: .healthy)
        await version.resume(callNumber: 3, with: "3.0.0")
        await gen3.value

        #expect(model.healthDisplay == .healthy)
        #expect(model.journalVersion == "3.0.0")
    }

    @Test func refreshRunStateDirectCancellationPreservesStateAndPreCancelledCallerLeavesLiveRefreshAlone() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = try makeSupervisor()
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        let executableURL = URL(fileURLWithPath: "/Applications/Journal.app/Contents/MacOS/journal")
        let health = PausedRunStateProbe<JournalHealthCheckResult>()
        let version = PausedRunStateProbe<String?>()
        let model = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { _, _ in await health.run() },
            fetchVersion: { _, _ in await version.run() },
            versionExecutableURL: { executableURL }
        )

        // Seed valid state first.
        let seed = Task { await model.refreshRunState() }
        await health.waitUntilStarted(callNumber: 1)
        await version.waitUntilStarted(callNumber: 1)
        await health.resume(callNumber: 1, with: .healthy)
        await version.resume(callNumber: 1, with: "2.0.107")
        await seed.value
        #expect(model.healthDisplay == .healthy)
        #expect(model.journalVersion == "2.0.107")

        // Direct outer cancellation cancels both probes; even when cancelled probes return
        // .unknown / nil (matching JournalHealthCheck's contract), committed state stays intact.
        let direct = Task { await model.refreshRunState() }
        await health.waitUntilStarted(callNumber: 2)
        await version.waitUntilStarted(callNumber: 2)
        direct.cancel()
        await health.waitUntilCancelled(callNumber: 2)
        await version.waitUntilCancelled(callNumber: 2)
        await health.resume(callNumber: 2, with: .unknown(JournalDiagnostic(commandLabel: "health")))
        await version.resume(callNumber: 2, with: nil)
        await direct.value
        #expect(model.healthDisplay == .healthy)
        #expect(model.journalVersion == "2.0.107")

        // An already-cancelled caller must not abort a live refresh or overwrite state.
        let live = Task { await model.refreshRunState() }
        await health.waitUntilStarted(callNumber: 3)
        await version.waitUntilStarted(callNumber: 3)

        let preCancelled = Task {
            withUnsafeCurrentTask { $0?.cancel() }
            await model.refreshRunState()
        }
        await preCancelled.value

        #expect(await health.isCancelled(callNumber: 3) == false)
        #expect(await version.isCancelled(callNumber: 3) == false)
        await health.resume(callNumber: 3, with: .healthy)
        await version.resume(callNumber: 3, with: "2.0.109")
        await live.value
        #expect(model.healthDisplay == .healthy)
        #expect(model.journalVersion == "2.0.109")
    }

    @Test func synchronousCancellationImmediatelyAfterOpenPanePreventsProbesFromStarting() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let supervisor = try makeSupervisor()
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        let executableURL = URL(fileURLWithPath: "/Applications/Journal.app/Contents/MacOS/journal")
        let health = PausedRunStateProbe<JournalHealthCheckResult>()
        let version = PausedRunStateProbe<String?>()
        let model = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { _, _ in await health.run() },
            fetchVersion: { _, _ in await version.run() },
            versionExecutableURL: { executableURL }
        )

        // Rapid synchronous pane switch with zero yields must cancel before either probe starts.
        let switchTask = model.openPane(.runState)
        model.openPane(.home)
        await switchTask?.value
        #expect(await health.callCount == 0)
        #expect(await version.callCount == 0)
        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "unknown")

        // Synchronous termination cleanup right after openPane(.runState) must also prevent spawns.
        let quitTask = model.openPane(.runState)
        model.cancelBackgroundWork()
        await quitTask?.value
        #expect(await health.callCount == 0)
        #expect(await version.callCount == 0)
    }

    @Test func switchingAwayFromRunStateOrStoppingCancelsInFlightRunStateRefresh() async throws {
        let fixture = try makeConfiguredFixture()
        defer { fixture.clear() }
        let pausingRunner = PausingStopChildRunner()
        let supervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: pausingRunner,
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(supervisor)
        _ = await supervisor.start(journalRoot: try #require(fixture.config.journalRoot))
        let executableURL = URL(fileURLWithPath: "/Applications/Journal.app/Contents/MacOS/journal")
        let health = PausedRunStateProbe<JournalHealthCheckResult>()
        let version = PausedRunStateProbe<String?>()
        let model = makeModel(
            config: fixture.config,
            supervisor: supervisor,
            fetchHealth: { _, _ in await health.run() },
            fetchVersion: { _, _ in await version.run() },
            versionExecutableURL: { executableURL }
        )

        // Leaving Run State cancels both in-flight probes and ignores late values.
        let runTask = model.openPane(.runState)
        await health.waitUntilStarted(callNumber: 1)
        await version.waitUntilStarted(callNumber: 1)
        model.openPane(.home)
        await health.waitUntilCancelled(callNumber: 1)
        await version.waitUntilCancelled(callNumber: 1)
        await health.resume(callNumber: 1, with: .healthy)
        await version.resume(callNumber: 1, with: "2.0.107")
        await runTask?.value
        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "unknown")

        // cancelBackgroundWork (used on termination) also cancels an in-flight Run State refresh.
        let runTask2 = model.openPane(.runState)
        await health.waitUntilStarted(callNumber: 2)
        await version.waitUntilStarted(callNumber: 2)
        model.cancelBackgroundWork()
        await health.waitUntilCancelled(callNumber: 2)
        await version.waitUntilCancelled(callNumber: 2)
        await health.resume(callNumber: 2, with: .healthy)
        await version.resume(callNumber: 2, with: "2.0.108")
        await runTask2?.value
        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "unknown")

        // stopJournal cancels an in-flight Run State refresh BEFORE supervisor.stop() finishes
        // (pausingRunner holds stop() suspended so post-stop refresh cannot mask a missing cancel).
        let runTask3 = model.openPane(.runState)
        await health.waitUntilStarted(callNumber: 3)
        await version.waitUntilStarted(callNumber: 3)
        model.stopJournal()
        await pausingRunner.waitUntilStopEntered()
        await health.waitUntilCancelled(callNumber: 3)
        await version.waitUntilCancelled(callNumber: 3)
        await health.resume(callNumber: 3, with: .healthy)
        await version.resume(callNumber: 3, with: "2.0.109")
        await runTask3?.value
        #expect(await health.callCount == 3)
        #expect(await version.callCount == 3)
        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "unknown")

        // Once stop() finishes, the post-stop refresh runs and publishes the version.
        await pausingRunner.resumeStop()
        await version.waitUntilStarted(callNumber: 4)
        await version.resume(callNumber: 4, with: "2.0.110")
        while model.journalVersion != "2.0.110" { await Task.yield() }
        #expect(model.healthDisplay == .unknown)
        #expect(model.journalVersion == "2.0.110")
    }

    private func makeConfiguredFixture() throws -> AppFixture {
        let fixture = makeUnconfiguredFixture()
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("journal-window-model-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        fixture.config.journalRoot = root
        return fixture
    }

    private func makeSupervisor() throws -> JournalSupervisor {
        let supervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makeRuntime())),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(supervisor)
        return supervisor
    }

    private func makeUnconfiguredFixture() -> AppFixture {
        let suiteName = "app.solstone.journal.window-model.\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defaults.removePersistentDomain(forName: suiteName)
        let config = JournalAppConfig(defaults: defaults, loginItemManager: WindowModelFakeLoginItemManager())
        return AppFixture(suiteName: suiteName, defaults: defaults, config: config)
    }

    private func makeModel(
        config: JournalAppConfig,
        supervisor: JournalSupervisor = JournalSupervisor(),
        baseURL: String = "http://127.0.0.1:5015",
        fetchIdentity: JournalWindowModel.IdentityFetch? = { _ in .unavailable },
        identityRetryPause: @escaping JournalWindowModel.IdentityRetryPause = {},
        fetchDiskUsage: JournalWindowModel.DiskUsageFetch? = { _ in 0 },
        fetchHealth: JournalWindowModel.HealthFetch? = { _, _ in .unknown(JournalDiagnostic(commandLabel: "health")) },
        fetchVersion: JournalWindowModel.VersionFetch? = { _, _ in nil },
        versionExecutableURL: @escaping JournalWindowModel.VersionExecutableURLProvider = { JournalCommandLine.currentExecutableURL() },
        aboutOSVersion: @escaping JournalWindowModel.AboutStringProvider = { "15.6" },
        aboutArch: @escaping JournalWindowModel.AboutArchProvider = { "arm64" },
        appBuild: String = "67",
        onIdentityMark: JournalWindowModel.IdentityMarkObserver? = nil,
        browserLink: @escaping @Sendable (String) async throws -> URL = { _ in throw LocalHTTPError.unavailable }
    ) -> JournalWindowModel {
        JournalWindowModel(
            config: config,
            supervisor: supervisor,
            baseURL: baseURL,
            browserLink: browserLink,
            fetchIdentity: fetchIdentity,
            identityRetryPause: identityRetryPause,
            fetchDiskUsage: fetchDiskUsage,
            fetchHealth: fetchHealth,
            fetchVersion: fetchVersion,
            versionExecutableURL: versionExecutableURL,
            aboutOSVersion: aboutOSVersion,
            aboutArch: aboutArch,
            appBuild: appBuild,
            onIdentityMark: onIdentityMark
        )
    }
}

private enum TestError: Error {
    case requested
}

private struct AppFixture {
    let suiteName: String
    let defaults: UserDefaults
    let config: JournalAppConfig

    @MainActor
    func clear() {
        if let root = config.journalRoot {
            try? FileManager.default.removeItem(at: root)
        }
        defaults.removePersistentDomain(forName: suiteName)
    }
}

private actor IdentityCounter {
    private let read: JournalIdentityRead
    private var calls = 0

    init(read: JournalIdentityRead) {
        self.read = read
    }

    var count: Int { calls }

    func fetch() -> JournalIdentityRead {
        calls += 1
        return read
    }
}

private actor IdentitySequence {
    private var reads: [JournalIdentityRead]
    private(set) var count = 0

    init(reads: [JournalIdentityRead]) { self.reads = reads }

    func fetch() -> JournalIdentityRead {
        count += 1
        return reads.isEmpty ? .unavailable : reads.removeFirst()
    }
}

private actor PausedIdentityFetch {
    private var result: CheckedContinuation<JournalIdentityRead, Never>?
    private var started: CheckedContinuation<Void, Never>?
    private(set) var count = 0

    func fetch() async -> JournalIdentityRead {
        count += 1
        return await withCheckedContinuation { continuation in
            result = continuation
            started?.resume()
            started = nil
        }
    }

    func waitUntilStarted() async {
        guard result == nil else { return }
        await withCheckedContinuation { started = $0 }
    }

    func resume(with read: JournalIdentityRead) {
        result?.resume(returning: read)
        result = nil
    }
}

private actor PausedRunStateProbe<Value: Sendable> {
    private var calls = 0
    private var startWaiters: [Int: CheckedContinuation<Void, Never>] = [:]
    private var cancelWaiters: [Int: CheckedContinuation<Void, Never>] = [:]
    private var cancelledCalls: Set<Int> = []
    private var continuations: [Int: CheckedContinuation<Value, Never>] = [:]
    private var queuedResults: [Int: Value] = [:]

    var callCount: Int { calls }

    func run() async -> Value {
        calls += 1
        let id = calls
        startWaiters.removeValue(forKey: id)?.resume()
        return await withTaskCancellationHandler {
            await withCheckedContinuation { continuation in
                if let queued = queuedResults.removeValue(forKey: id) {
                    continuation.resume(returning: queued)
                } else {
                    continuations[id] = continuation
                }
            }
        } onCancel: {
            Task { await self.markCancelled(id) }
        }
    }

    private func markCancelled(_ id: Int) {
        cancelledCalls.insert(id)
        cancelWaiters.removeValue(forKey: id)?.resume()
    }

    func isCancelled(callNumber: Int) -> Bool {
        cancelledCalls.contains(callNumber)
    }

    func waitUntilStarted(callNumber: Int) async {
        if calls >= callNumber { return }
        await withCheckedContinuation { continuation in
            if calls >= callNumber {
                continuation.resume()
            } else {
                startWaiters[callNumber] = continuation
            }
        }
    }

    func waitUntilCancelled(callNumber: Int) async {
        if cancelledCalls.contains(callNumber) { return }
        await withCheckedContinuation { continuation in
            if cancelledCalls.contains(callNumber) {
                continuation.resume()
            } else {
                cancelWaiters[callNumber] = continuation
            }
        }
    }

    func resume(callNumber: Int, with value: Value) {
        if let continuation = continuations.removeValue(forKey: callNumber) {
            continuation.resume(returning: value)
        } else {
            queuedResults[callNumber] = value
        }
    }
}

private final class PausingStopChildRunner: SupervisedChildRunning, @unchecked Sendable {
    private let inner = MockSupervisedChildRunner()
    private let stopGate = StopGate()

    func start(
        runtime: MaterializedRuntime,
        journalRoot: URL,
        port: Int,
        receiptContext: JournalRuntimeEntryReceiptContext
    ) async throws {
        try await inner.start(runtime: runtime, journalRoot: journalRoot, port: port, receiptContext: receiptContext)
    }

    func restart() async throws { try await inner.restart() }

    func stop() async {
        await stopGate.enterAndWait()
        await inner.stop()
    }

    func stopForTermination() async { await inner.stopForTermination() }
    func currentRuntimeKey() async -> String? { await inner.currentRuntimeKey() }
    func currentIdentity() async -> SupervisedChildIdentity? { await inner.currentIdentity() }
    func terminalReason() async -> JournalDiagnostic? { await inner.terminalReason() }
    func markReady(identity: SupervisedChildIdentity) async -> Bool { await inner.markReady(identity: identity) }

    func waitUntilStopEntered() async { await stopGate.waitUntilEntered() }
    func resumeStop() async { await stopGate.resume() }
}

private actor StopGate {
    private var entered = false
    private var resumed = false
    private var enterWaiter: CheckedContinuation<Void, Never>?
    private var stopWaiter: CheckedContinuation<Void, Never>?

    func enterAndWait() async {
        entered = true
        enterWaiter?.resume()
        enterWaiter = nil
        if resumed { return }
        await withCheckedContinuation { stopWaiter = $0 }
    }

    func waitUntilEntered() async {
        if entered { return }
        await withCheckedContinuation { enterWaiter = $0 }
    }

    func resume() {
        resumed = true
        stopWaiter?.resume()
        stopWaiter = nil
    }
}

@MainActor
private final class OpenURLCapture {
    private(set) var urls: [URL] = []

    var absoluteStrings: [String] { urls.map(\.absoluteString) }

    func append(_ url: URL) {
        urls.append(url)
    }
}

private actor LinkRequests {
    private(set) var paths: [String] = []
    func record(_ path: String) { paths.append(path) }
}

@MainActor
private final class IdentityMarkCapture {
    private var marks: [JournalMark] = []

    func append(_ mark: JournalMark) {
        marks.append(mark)
    }

    func snapshot() -> [JournalMark] {
        marks
    }
}

@MainActor
private final class WindowModelFakeLoginItemManager: LoginItemManaging {
    var status: SMAppService.Status = .notRegistered

    func register() throws {}
    func unregister() throws {}
    func unregisterAwaitingCompletion() async throws {}
}

@MainActor
private final class WindowModelNoopUpdater: SparkleUpdating {
    var automaticallyChecksForUpdates = false
    var automaticallyDownloadsUpdates = false
    var updateCheckInterval: TimeInterval = 86_400
    var sessionInProgress = false
    var userAgentString = "journal test"
    func checkForUpdates() {}
    func checkForUpdatesInBackground() {}
    func start() throws {}
}

