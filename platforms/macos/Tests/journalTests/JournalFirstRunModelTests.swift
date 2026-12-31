// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation
import JournalMarkKit
import JournalRuntime
import JournalRuntimeTestSupport
import Observation
import ServiceManagement
import SolstoneCore
import Testing
@testable import journal

@MainActor
@Suite("JournalFirstRunModel")
struct JournalFirstRunModelTests {
    @Test(arguments: [false, true])
    func skillNoticeSurvivesSetupAndAdoptionUntilDismissed(adopting: Bool) async throws {
        let root = try makeTemporaryDirectory()
        let store = FakeFirstRunHandoffStore(handoff: adopting ? migrationHandoff(root: root) : nil)
        let fixture = makeModel(startResults: [true], probeResults: [.complete], handoffStore: store)
        let hint = "relancer '/café  du jour'"
        fixture.setupRunner.warnings = [
            .warning(step: "skills_journal", text: "conservé", fixHint: hint),
            .warning(step: "skills_user", text: "other", fixHint: "skip"),
        ]
        let model = fixture.model
        model.journalRoot = root
        if adopting { await model.adoptFromHandoff() }
        else { await model.continueFromNameLocation() }
        #expect(model.route == .home)
        #expect(model.skillNotice == JournalSkillNotice(text: "conservé", fixHint: hint))
        model.dismissSkillNotice()
        await model.reconcileForReopen()
        #expect(model.skillNotice == nil)
    }

    @Test(arguments: ["clean", "other", "failed", "superseded", "changed"])
    func skillNoticeRequiresCurrentSuccessfulConflict(_ scenario: String) async throws {
        let fixture = makeModel(startResults: [true], probeResults: [.complete])
        let model = fixture.model
        let next = try makeTemporaryDirectory()
        if scenario == "other" {
            fixture.setupRunner.warnings = [
                .warning(step: "doctor", text: "other", fixHint: "skip"),
                .warning(step: "skills_journal", text: "missing", fixHint: nil),
                .warning(step: "skills_journal", text: "empty", fixHint: "  "),
            ]
        } else if scenario != "clean" {
            fixture.setupRunner.warnings = [.warning(step: "skills_journal", text: "old", fixHint: "private")]
            fixture.setupRunner.beforeReturn = { [weak model] in
                #expect(model?.skillNotice == nil)
                if scenario == "failed" { throw JournalSetupRunnerError.duplicateCompletion(log: "") }
                if scenario == "changed" { model?.journalRoot = next }
                else { model?.advanceEpoch() }
            }
        }
        await model.continueFromNameLocation()
        #expect(model.skillNotice == nil)
        if scenario == "clean" || scenario == "other" {
            #expect(model.route == .home)
            #expect(!model.setupRenderedLog.isEmpty)
        } else {
            #expect(model.setupRenderedLog.isEmpty)
        }
    }

    @Test(arguments: [false, true])
    func legacyRetryAfterProbeFailureReusesTheRunningSupervisor(adopting: Bool) async throws {
        let trace = FirstRunTrace()
        let root = try makeTemporaryDirectory()
        let handoff = FakeFirstRunHandoffStore(handoff: adopting ? migrationHandoff(root: root) : nil)
        var live = false
        let fixture = makeModel(
            trace: trace, startResults: [true, false], probeResults: [.incomplete, .complete],
            probeErrors: [URLError(.cannotConnectToHost)], handoffStore: handoff,
            supervisorIsLive: { _ in live },
            didStartSupervisor: { live = $0 }
        )
        fixture.model.journalRoot = root
        if adopting { await fixture.model.adoptFromHandoff() }
        else { await fixture.model.continueFromNameLocation() }
        #expect(live)
        #expect(fixture.model.errorMessage != nil)
        #expect(handoff.consumeCount == 0)

        if adopting { await fixture.model.retryAdopt() }
        else { await fixture.model.retrySetup() }
        #expect(await trace.snapshot() == ["setup", "supervisor", "probe", "probe", "probe"])
        #expect(fixture.model.route == .home)
        #expect(fixture.model.errorMessage == nil)
        #expect(fixture.browser.opened.count == 1)
        #expect(handoff.consumeCount == (adopting ? 1 : 0))
    }

    @Test func resumedLegacyProbeFailureShowsRecoveryAndRetryReusesTheRuntime() async throws {
        let trace = FirstRunTrace()
        var live = false
        let fixture = makeModel(
            trace: trace, startResults: [true, false], probeResults: [.complete],
            probeErrors: [URLError(.timedOut)], supervisorIsLive: { _ in live },
            didStartSupervisor: { live = $0 }
        )
        await fixture.model.resumeConfiguredRoot(try makeTemporaryDirectory())
        #expect(fixture.model.route == .ritual(.setupProgress))
        #expect(fixture.model.errorMessage != nil)
        await fixture.model.retrySetup()
        #expect(await trace.snapshot() == ["supervisor", "probe", "probe"])
        #expect(fixture.model.route == .home)
        #expect(fixture.model.errorMessage == nil)
    }

    @Test func legacyRetryRestartsARuntimeThatStoppedAfterTheFailedProbe() async throws {
        let trace = FirstRunTrace()
        var live = false
        let fixture = makeModel(
            trace: trace, startResults: [true, true], probeResults: [.complete],
            probeErrors: [URLError(.timedOut)], supervisorIsLive: { _ in live },
            didStartSupervisor: { live = $0 }
        )
        await fixture.model.continueFromNameLocation()
        #expect(fixture.model.errorMessage != nil)
        live = false
        await fixture.model.retrySetup()
        #expect(await trace.snapshot() == ["setup", "supervisor", "probe", "setup", "supervisor", "probe"])
        #expect(fixture.model.route == .home)
    }

    @Test func aLiveRuntimeForAnotherRootDoesNotSkipSetup() async throws {
        let trace = FirstRunTrace()
        let liveRoot = try makeTemporaryDirectory()
        let fixture = makeModel(trace: trace, startResults: [true], probeResults: [.complete],
            supervisorIsLive: { $0.standardizedFileURL == liveRoot.standardizedFileURL })
        fixture.model.journalRoot = try makeTemporaryDirectory()
        await fixture.model.retrySetup()
        #expect(await trace.snapshot() == ["setup", "supervisor", "probe"])
        #expect(fixture.model.route == .home)
    }

    @Test func cancelledRetryDoesNotProbeALiveRuntime() async {
        let trace = FirstRunTrace()
        let fixture = makeModel(trace: trace, startResults: [], probeResults: [],
            supervisorIsLive: { _ in true })
        let retry = Task { @MainActor in
            withUnsafeCurrentTask { $0?.cancel() }
            await fixture.model.retrySetup()
        }
        await retry.value
        #expect(await trace.snapshot().isEmpty)
    }

    @Test func resumingALiveLegacyJournalDoesNotStartItAgain() async throws {
        let trace = FirstRunTrace()
        let fixture = makeModel(trace: trace, startResults: [], probeResults: [.complete], supervisorIsLive: { _ in true })
        await fixture.model.resumeConfiguredRoot(try makeTemporaryDirectory())
        #expect(await trace.snapshot() == ["probe"])
        #expect(fixture.model.route == .home)
    }

    @Test func resumingAJournalTheTerminalServiceRunsTakesItOver() async throws {
        let trace = FirstRunTrace()
        let fixture = makeModel(
            trace: trace,
            startResults: [true],
            probeResults: [.complete],
            externalSupervisorIsLive: { _ in true },
            terminalServiceRunsJournal: { _ in true }
        )
        await fixture.model.resumeConfiguredRoot(try makeTemporaryDirectory())
        #expect(await trace.snapshot() == ["supervisor", "probe"])
        #expect(fixture.model.route == .home)
    }

    @Test func resumingAJournalAnotherSupervisorRunsLeavesItRunning() async throws {
        let trace = FirstRunTrace()
        let fixture = makeModel(
            trace: trace,
            startResults: [],
            probeResults: [.complete],
            externalSupervisorIsLive: { _ in true },
            terminalServiceRunsJournal: { _ in false }
        )
        await fixture.model.resumeConfiguredRoot(try makeTemporaryDirectory())
        #expect(await trace.snapshot() == ["probe"])
        #expect(fixture.model.route == .home)
    }

    @Test func legacyReopenPreservesUnfinishedSetupAndDoesNotOpenTheBrowser() async {
        let trace = FirstRunTrace()
        let fixture = makeModel(trace: trace, startResults: [], probeResults: [.complete])
        for step in [JournalFirstRunStep.nameLocation, .setupProgress, .finishInBrowser] {
            fixture.model.route = .ritual(step)
            await fixture.model.reconcileForReopen()
            #expect(fixture.model.route == .ritual(step))
        }
        #expect(await trace.snapshot().isEmpty)
        #expect(fixture.browser.opened.isEmpty)
    }

    @Test func legacyReopenDoesNotRestartAConfiguredJournal() async throws {
        let trace = FirstRunTrace()
        let config = makeConfig()
        config.journalRoot = try makeTemporaryDirectory()
        let fixture = makeModel(trace: trace, config: config, startResults: [true], probeResults: [.complete])
        await fixture.model.reconcileActivation()
        let first = await trace.snapshot()
        await fixture.model.reconcileForReopen()
        #expect(await trace.snapshot() == first)
        #expect(fixture.model.route == .home)
    }

    @Test(.timeLimit(.minutes(1))) func terminationAwaitsCancelledSetupAndNeverStartsSupervisor() async throws {
        let setup = CancellationAwareSetupRunner()
        var starts = 0
        let model = JournalFirstRunModel(
            config: makeConfig(), setupRunner: setup,
            startSupervisor: { _ in starts += 1; return true },
            externalSupervisorIsLive: { _ in false }
        )
        let task = Task { await model.runSetupThenStartSupervisor() }
        await setup.waitUntilEntered()
        #expect(await setup.entered)
        await model.prepareForTermination()
        #expect(await setup.cancelled)
        await task.value
        #expect(starts == 0)
    }

    @Test func theFirstRunPageOpensThroughALinkAndAFailedLinkOpensNothing() async throws {
        let linked = makeModel(
            startResults: [true],
            probeResults: [.incomplete, .complete],
            browserLink: { path in
                #expect(path == "/init")
                return URL(string: "http://localhost:15415/?auth=one-time")!
            }
        )
        await linked.model.continueFromNameLocation()
        #expect(linked.browser.opened == [URL(string: "http://localhost:15415/?auth=one-time")!])

        let failed = makeModel(
            startResults: [true],
            probeResults: [.incomplete, .complete],
            browserLink: { _ in throw LocalHTTPError.linkFailed }
        )
        await failed.model.continueFromNameLocation()
        #expect(failed.browser.opened.isEmpty)
        #expect(failed.routes.contains(.ritual(.finishInBrowser)))
    }

    @Test func createFlowOpensTheJournalPageThenLandsHomeWhenTheJournalSaysDone() async throws {
        let trace = FirstRunTrace()
        let fixture = makeModel(
            trace: trace,
            startResults: [true],
            probeResults: [.incomplete, .incomplete, .complete]
        )

        await fixture.model.continueFromNameLocation()

        #expect(await trace.snapshot() == ["setup", "supervisor", "probe", "probe", "probe"])
        #expect(fixture.browser.opened == [URL(string: "http://127.0.0.1:5015/init")!])
        #expect(fixture.routes.contains(.ritual(.finishInBrowser)))
        #expect(fixture.model.route == .home)
        #expect(fixture.model.errorMessage == nil)
    }

    @Test func alreadyCompleteJournalGoesStraightHomeWithoutTheBrowser() async throws {
        let trace = FirstRunTrace()
        let fixture = makeModel(trace: trace, startResults: [true], probeResults: [.complete])

        await fixture.model.resumeConfiguredRoot(try makeTemporaryDirectory())

        #expect(await trace.snapshot() == ["supervisor", "probe"])
        #expect(fixture.browser.opened.isEmpty)
        #expect(fixture.model.route == .home)
    }

    @Test func resumePreSetupRunsSetupThenHandsOffToTheBrowser() async throws {
        let trace = FirstRunTrace()
        let fixture = makeModel(
            trace: trace,
            startResults: [false, true],
            probeResults: [.incomplete, .complete]
        )

        await fixture.model.resumeConfiguredRoot(try makeTemporaryDirectory())

        #expect(await trace.snapshot() == ["supervisor", "setup", "supervisor", "probe", "probe"])
        #expect(fixture.browser.opened.count == 1)
        #expect(fixture.model.route == .home)
    }

    @Test func landingHomeReadsTheIdentitySoTheMarkReachesTheIcon() async throws {
        let capture = IdentityMarkSpy()
        let fixture = makeModel(
            startResults: [true],
            probeResults: [.incomplete, .complete],
            fetchIdentity: { _ in .mark(.uiTestSample) },
            onIdentityMark: { capture.append($0) }
        )

        await fixture.model.continueFromNameLocation()

        #expect(fixture.model.route == .home)
        #expect(capture.snapshot() == [.uiTestSample])
        #expect(fixture.windowModel.markPresentation == .mark(.uiTestSample))
    }

    @Test(.timeLimit(.minutes(1))) func reopeningAfterTheTabClosesOpensThePageAgainWithoutASecondPoll() async throws {
        let gate = ProbeGate()
        let fixture = makeModel(
            startResults: [true],
            probeResults: [],
            initClient: gate,
            browserPollInterval: .seconds(30)
        )
        let run = Task { await fixture.model.continueFromNameLocation() }
        // The probe after start, then the wait's first probe; the wait then sleeps.
        await gate.waitForCalls(2)
        #expect(fixture.model.route == .ritual(.finishInBrowser))

        fixture.model.reopenInBrowser()
        try await Task.sleep(for: .milliseconds(100))

        // A second wait would probe at once; the live one is still asleep.
        #expect(await gate.calls == 2)
        #expect(fixture.browser.opened.count == 2)

        await fixture.model.prepareForTermination()
        run.cancel()
    }

    @Test func probeErrorsWhileWaitingKeepWaitingWithoutAnError() async throws {
        let fixture = makeModel(
            startResults: [true],
            probeResults: [.incomplete],
            probeErrors: [nil, URLError(.cannotConnectToHost), URLError(.timedOut), nil],
            trailingProbe: .complete
        )

        await fixture.model.continueFromNameLocation()

        #expect(fixture.model.route == .home)
        #expect(fixture.model.errorMessage == nil)
        #expect(fixture.routes.contains(.ritual(.finishInBrowser)))
        #expect(fixture.browser.opened.count == 1)
        #expect(fixture.setupRunner.skipModelInstallFlags == [false])
    }

    @Test(.timeLimit(.minutes(1))) func terminationWhileWaitingStopsPollingAndNeverLandsHome() async throws {
        let gate = ProbeGate()
        let fixture = makeModel(startResults: [true], probeResults: [], initClient: gate)
        let run = Task { await fixture.model.continueFromNameLocation() }
        await gate.waitForCalls(2)

        await fixture.model.prepareForTermination()
        try await Task.sleep(for: .milliseconds(20))
        let after = await gate.calls
        try await Task.sleep(for: .milliseconds(100))

        // Not awaiting `run` on purpose: a wait that ignored termination would never
        // return, and this must fail rather than hang.
        #expect(await gate.calls == after)
        #expect(fixture.model.route == .ritual(.finishInBrowser))
        run.cancel()
    }

    @Test func browserThatWillNotOpenKeepsTheStateWithoutAnError() async throws {
        let fixture = makeModel(
            startResults: [true],
            probeResults: [.incomplete, .complete],
            opens: false
        )

        await fixture.model.continueFromNameLocation()

        #expect(fixture.browser.opened.count == 1)
        #expect(fixture.routes.contains(.ritual(.finishInBrowser)))
        #expect(fixture.model.errorMessage == nil)
        #expect(fixture.model.route == .home)
    }

    @Test func firstProbeFailureAfterStartIsShown() async throws {
        let fixture = makeModel(
            startResults: [true],
            probeResults: [],
            probeErrors: [URLError(.cannotConnectToHost)]
        )

        await fixture.model.continueFromNameLocation()

        #expect(fixture.model.errorMessage != nil)
        #expect(fixture.browser.opened.isEmpty)
        #expect(fixture.model.route == .ritual(.setupProgress))
    }

    @Test func discoveryHandoffQualifiesSeedsNameLocationAndConsumesOnContinue() async throws {
        let root = try makeTemporaryDirectory()
        let handoffStore = FakeFirstRunHandoffStore(handoff: discoveryHandoff(root: root))
        let fileReader = FakeFirstRunJournalFileReader()
        fileReader.directories = [root.standardizedFileURL.path, root.appendingPathComponent("config", isDirectory: true).path]
        let fixture = makeModel(
            startResults: [true],
            probeResults: [.complete],
            handoffStore: handoffStore,
            journalFileReader: fileReader,
            discoveryQualificationTimeout: 0.05
        )

        await fixture.model.reconcileActivation()

        #expect(fixture.model.route == .ritual(.nameLocation))
        #expect(fixture.model.journalRoot == root.standardizedFileURL)
        #expect(handoffStore.consumeCount == 0)

        await fixture.model.continueFromNameLocation()

        #expect(handoffStore.consumeCount == 1)
        #expect(fixture.setupRunner.calls == 1)
        #expect(fixture.setupRunner.skipModelInstallFlags == [false])
        #expect(fixture.setupRunner.rootsSnapshot == [root.standardizedFileURL])
    }

    @Test func discoveryHandoffNoLongerQualifiesConsumesAndCreatesAtDefault() async throws {
        let staleRoot = try makeTemporaryDirectory()
        let configuredRoot = try makeTemporaryDirectory()
        let config = makeConfig()
        config.journalRoot = configuredRoot
        let handoffStore = FakeFirstRunHandoffStore(handoff: discoveryHandoff(root: staleRoot))
        let fileReader = FakeFirstRunJournalFileReader()
        fileReader.directories = [staleRoot.standardizedFileURL.path]
        let fixture = makeModel(
            config: config,
            startResults: [],
            probeResults: [],
            handoffStore: handoffStore,
            journalFileReader: fileReader,
            discoveryQualificationTimeout: 0.05
        )

        await fixture.model.reconcileActivation()

        #expect(fixture.model.route == .ritual(.nameLocation))
        #expect(fixture.model.journalRoot == defaultJournalRoot())
        #expect(fixture.config.journalRoot == nil)
        #expect(handoffStore.consumeCount == 1)
        #expect(fixture.setupRunner.calls == 0)
    }

    @Test func discoveryHandoffStallConsumesAndCreatesAtDefault() async throws {
        let staleRoot = try makeTemporaryDirectory()
        let handoffStore = FakeFirstRunHandoffStore(handoff: discoveryHandoff(root: staleRoot))
        let fileReader = FakeFirstRunJournalFileReader()
        fileReader.directoryStalls = [staleRoot.standardizedFileURL.path]
        let fixture = makeModel(
            startResults: [],
            probeResults: [],
            handoffStore: handoffStore,
            journalFileReader: fileReader,
            discoveryQualificationTimeout: 0.05
        )
        await fixture.model.reconcileActivation()

        // Completion is the timeout proof: the stalled probe only returns on
        // cancellation, so reaching these asserts means qualification was cut off.
        #expect(fixture.model.route == .ritual(.nameLocation))
        #expect(fixture.model.journalRoot == defaultJournalRoot())
        #expect(handoffStore.consumeCount == 1)
    }

    @Test func migrationHandoffStillUsesAdoptRoute() async throws {
        let trace = FirstRunTrace()
        let root = try makeTemporaryDirectory()
        let handoffStore = FakeFirstRunHandoffStore(handoff: migrationHandoff(root: root))
        let fixture = makeModel(
            trace: trace,
            startResults: [false],
            probeResults: [],
            handoffStore: handoffStore
        )

        await fixture.model.reconcileActivation()

        #expect(fixture.model.route == .adopting)
        #expect(fixture.config.journalRoot == root.standardizedFileURL)
        #expect(handoffStore.consumeCount == 0)
        #expect(fixture.model.errorMessage != nil)
        #expect(fixture.setupRunner.rootsSnapshot == [root.standardizedFileURL])
        #expect(fixture.setupRunner.skipModelInstallFlags == [false])
        #expect(await trace.snapshot() == ["setup", "supervisor"])
    }

    @Test func codedSystemFailureStaysOutOfPrimaryCopy() async {
        let fixture = makeModel(
            startResults: [true], probeResults: [.complete],
            setupError: JournalSetupRunnerError.setupFailed(
                errorCode: "setup_unhandled_exception",
                message: "disk full token=" + String(repeating: "sensitive", count: 400)
            )
        )
        fixture.setupRunner.afterFailureEvent = { [weak model = fixture.model] in
            #expect(model?.currentStep == "prepare")
            #expect(model?.errorMessage == nil)
        }
        await fixture.model.runSetupThenStartSupervisor()
        #expect(fixture.model.errorMessage == JournalCopy.setupRunnerFailed())
        #expect(fixture.model.setupDiagnostic?.contains("disk full") == true)
        #expect(fixture.model.setupDiagnostic?.contains("sensitive") == false)
        await fixture.model.runSetupThenStartSupervisor()
        #expect(fixture.setupRunner.calls == 2)
        #expect(fixture.model.errorMessage == nil)
        #expect(fixture.model.setupDiagnostic == nil)
    }

    @Test func setupLogOpensOnlyWhenTheJournalThenCannotStart() async {
        let fixture = makeModel(startResults: [false, true], probeResults: [.complete])
        await fixture.model.runSetupThenStartSupervisor()
        #expect(fixture.model.errorMessage != nil)
        #expect(fixture.model.setupDiagnostic == nil)
        #expect(fixture.model.setupFailureDetail == "setup ok")
        await fixture.model.runSetupThenStartSupervisor()
        #expect(fixture.model.errorMessage == nil)
        #expect(!fixture.model.setupRenderedLog.isEmpty)
        #expect(fixture.model.setupFailureDetail == nil)
    }

    @Test func aFailureWithNoMessageOpensTheEndOfTheLogWithoutSecrets() async throws {
        let log = String(repeating: "doctor started\n", count: 400) + "token=sensitive\nlast line\n"
        for error: JournalSetupRunnerError in [
            .timedOut(timeout: .seconds(1), log: log), .duplicateCompletion(log: log), .missingCompletion(log: log)
        ] {
            let fixture = makeModel(startResults: [], probeResults: [], setupError: error)
            await fixture.model.runSetupThenStartSupervisor()
            #expect(fixture.model.errorMessage != nil)
            let detail = try #require(fixture.model.setupFailureDetail)
            #expect(detail.hasSuffix("last line"))
            #expect(!detail.contains("sensitive"))
            #expect(detail.count <= 2048)
        }
    }

    @Test func permanentSetupRefusalsHaveSpecificGuidance() async {
        for (code, guidance) in [
            ("journal_dir_invalid", JournalCopy.setupLocationInvalid()),
            ("installation_identity_refused", JournalCopy.setupIdentityRefused())
        ] {
            let fixture = makeModel(
                startResults: [], probeResults: [],
                setupError: JournalSetupRunnerError.setupFailed(errorCode: code, message: "/private/example")
            )
            await fixture.model.runSetupThenStartSupervisor()
            #expect(fixture.model.errorMessage == guidance)
            #expect(fixture.model.setupDiagnostic == "/private/example")
        }
    }

    @Test func migrationSetupFailureKeepsHandoffAndDoesNotStartSupervisor() async throws {
        let trace = FirstRunTrace()
        let root = try makeTemporaryDirectory()
        let handoffStore = FakeFirstRunHandoffStore(handoff: migrationHandoff(root: root))
        let fixture = makeModel(
            trace: trace,
            startResults: [true],
            probeResults: [],
            setupError: JournalSetupRunnerError.setupFailed(
                errorCode: "doctor_failed",
                message: "fixture setup failed", details: "failed check"
            ),
            handoffStore: handoffStore
        )

        await fixture.model.reconcileActivation()

        #expect(fixture.model.route == .adopting)
        #expect(fixture.config.journalRoot == root.standardizedFileURL)
        #expect(handoffStore.consumeCount == 0)
        #expect(fixture.model.errorMessage == "fixture setup failed")
        #expect(fixture.model.setupDiagnostic?.contains("failed check") == true)
        #expect(fixture.setupRunner.rootsSnapshot == [root.standardizedFileURL])
        #expect(await trace.snapshot() == ["setup"])
    }

    @Test func migrationRetryRepeatsSetupAndConsumesOnlyAfterStart() async throws {
        let trace = FirstRunTrace()
        let root = try makeTemporaryDirectory()
        let handoffStore = FakeFirstRunHandoffStore(handoff: migrationHandoff(root: root))
        let fixture = makeModel(
            trace: trace,
            startResults: [false, true],
            probeResults: [.complete],
            handoffStore: handoffStore
        )

        await fixture.model.reconcileActivation()
        #expect(handoffStore.consumeCount == 0)

        await fixture.model.reconcileActivation()

        #expect(fixture.model.route == .home)
        #expect(handoffStore.consumeCount == 1)
        #expect(fixture.setupRunner.rootsSnapshot == [
            root.standardizedFileURL,
            root.standardizedFileURL,
        ])
        #expect(fixture.setupRunner.skipModelInstallFlags == [false, false])
        #expect(await trace.snapshot() == [
            "setup",
            "supervisor",
            "setup",
            "supervisor",
            "probe",
        ])
    }

    @Test func corruptHandoffIsConsumedAndCreatesAtDefault() async throws {
        let configuredRoot = try makeTemporaryDirectory()
        let config = makeConfig()
        config.journalRoot = configuredRoot
        let handoffStore = FakeFirstRunHandoffStore(loadError: FakeHandoffLoadError.corrupt)
        let fixture = makeModel(
            config: config,
            startResults: [],
            probeResults: [],
            handoffStore: handoffStore
        )

        await fixture.model.reconcileActivation()

        #expect(fixture.model.route == .ritual(.nameLocation))
        #expect(fixture.model.route != .adopting)
        #expect(fixture.model.journalRoot == defaultJournalRoot())
        #expect(fixture.config.journalRoot == nil)
        #expect(handoffStore.consumeCount == 1)
        #expect(fixture.model.errorMessage == nil)
    }

    @Test func unknownProvenanceHandoffIsConsumedAndCreatesAtDefault() async throws {
        let unknownRoot = try makeTemporaryDirectory()
        let configuredRoot = try makeTemporaryDirectory()
        let config = makeConfig()
        config.journalRoot = configuredRoot
        let handoffStore = FakeFirstRunHandoffStore(
            handoff: handoff(root: unknownRoot, provenance: "unknown-provenance")
        )
        let fixture = makeModel(
            config: config,
            startResults: [],
            probeResults: [],
            handoffStore: handoffStore
        )

        await fixture.model.reconcileActivation()

        #expect(fixture.model.route == .ritual(.nameLocation))
        #expect(fixture.model.journalRoot == defaultJournalRoot())
        #expect(fixture.config.journalRoot == nil)
        #expect(handoffStore.consumeCount == 1)
        #expect(fixture.model.errorMessage == nil)
    }

    @Test func qualifiedDiscoveryAndAdoptSkipModelInstall() async throws {
        let copy = try loadQualifiedSetupCopy()
        let discoveryRoot = try makeTemporaryDirectory()
        let discoveryStore = FakeFirstRunHandoffStore(handoff: discoveryHandoff(root: discoveryRoot))
        let fileReader = FakeFirstRunJournalFileReader()
        fileReader.directories = [
            discoveryRoot.standardizedFileURL.path,
            discoveryRoot.appendingPathComponent("config", isDirectory: true).path,
        ]
        let discovery = makeModel(
            startResults: [true],
            probeResults: [.incomplete],
            handoffStore: discoveryStore,
            journalFileReader: fileReader,
            discoveryQualificationTimeout: 0.05,
            localSetupCapability: { true },
            loadSetupCopy: { copy },
            peer: QualifiedPeer()
        )

        await discovery.model.reconcileActivation()
        #expect(discovery.model.route == .ritual(.nameLocation))
        await discovery.model.continueFromNameLocation()
        #expect(discovery.setupRunner.skipModelInstallFlags == [true])
        #expect(discovery.browser.opened.isEmpty)

        let adoptRoot = try makeTemporaryDirectory()
        let adoptStore = FakeFirstRunHandoffStore(handoff: migrationHandoff(root: adoptRoot))
        let adopt = makeModel(
            startResults: [true],
            probeResults: [.incomplete],
            handoffStore: adoptStore,
            localSetupCapability: { true },
            loadSetupCopy: { copy },
            peer: QualifiedPeer()
        )

        await adopt.model.reconcileActivation()
        #expect(adopt.setupRunner.skipModelInstallFlags == [true])
        #expect(adopt.browser.opened.isEmpty)
        #expect(adopt.model.route != .ritual(.finishInBrowser))
    }

    @Test func qualifiedAdoptProbeFailureRetriesWithoutInstallingModelsOrOpeningTheBrowser() async throws {
        let copy = try loadQualifiedSetupCopy()
        let adoptRoot = try makeTemporaryDirectory()
        let adoptStore = FakeFirstRunHandoffStore(handoff: migrationHandoff(root: adoptRoot))
        let adopt = makeModel(
            startResults: [true],
            probeResults: [.incomplete],
            probeErrors: [URLError(.cannotConnectToHost)],
            handoffStore: adoptStore,
            localSetupCapability: { true },
            loadSetupCopy: { copy },
            peer: QualifiedPeer()
        )

        await adopt.model.reconcileActivation()
        #expect(adopt.model.route == .adopting)
        #expect(adopt.model.errorMessage != nil)
        #expect(adoptStore.consumeCount == 0)
        #expect(adopt.setupRunner.skipModelInstallFlags == [true])
        #expect(adopt.browser.opened.isEmpty)

        await adopt.model.retryAdopt()
        #expect(adopt.setupRunner.skipModelInstallFlags == [true, true])
        #expect(adopt.browser.opened.isEmpty)
        #expect(adopt.model.route != .ritual(.finishInBrowser))
        #expect(adopt.model.route != .ritual(.nameLocation))
        #expect(adoptStore.consumeCount == 1)
    }

    @Test func unqualifiedAdoptRetryKeepsModelInstall() async throws {
        let root = try makeTemporaryDirectory()
        let handoffStore = FakeFirstRunHandoffStore(handoff: migrationHandoff(root: root))
        let fixture = makeModel(
            startResults: [true],
            probeResults: [],
            setupError: JournalSetupRunnerError.setupFailed(
                errorCode: "doctor_failed",
                message: "fixture setup failed", details: "failed check"
            ),
            handoffStore: handoffStore
        )

        await fixture.model.reconcileActivation()
        await fixture.model.retryAdopt()

        #expect(fixture.setupRunner.skipModelInstallFlags == [false, false])
    }

    @Test func yieldActivationThenHideYieldsToTheSolstoneAppBeforeHiding() {
        var events: [String] = []
        JournalFirstRunModel.yieldActivationThenHide(
            yield: { events.append("yield:\($0)") },
            hide: { events.append("hide") }
        )
        #expect(events == ["yield:app.solstone.observer", "hide"])
    }

    @Test func envelopeMessagePrefersOwnerErrorForServerFailureCodes() {
        let fixture = makeModel(startResults: [], probeResults: [])
        for code in ["start_failed", "config_busy", "config_write_failed", "corrupt_config", "link_identity_error", "retry_failed", "restore_pending"] {
            let env = JournalDevicesErrorEnvelope(error: "owner-msg", reasonCode: code, detail: "raw-internal-detail")
            #expect(fixture.model.envelopeMessage(env, statusCode: 409) == "owner-msg")
            let emptyErr = JournalDevicesErrorEnvelope(error: nil, reasonCode: code, detail: "raw-internal-detail")
            #expect(fixture.model.envelopeMessage(emptyErr, statusCode: 409) != "raw-internal-detail")
        }
        let workerCancelEn = JournalDevicesErrorEnvelope(error: "Internal Server Error", reasonCode: "cancel_failed", detail: "join panic")
        #expect(fixture.model.envelopeMessage(workerCancelEn, statusCode: 500) == JournalFirstRunCopy.thinkingFailed)

        // Non-English localized 500 error must still suppress raw detail.
        let workerCancelDe = JournalDevicesErrorEnvelope(error: "Interner Serverfehler", reasonCode: "cancel_failed", detail: "join panic")
        #expect(fixture.model.envelopeMessage(workerCancelDe, statusCode: 500) == JournalFirstRunCopy.thinkingFailed)

        let spawnBlocking = JournalDevicesErrorEnvelope(error: "Interner Serverfehler", reasonCode: "spawn_blocking_failed", detail: "join panic")
        #expect(fixture.model.envelopeMessage(spawnBlocking, statusCode: 500) == JournalFirstRunCopy.thinkingFailed)

        let ownerIdentity = JournalDevicesErrorEnvelope(error: "Interner Serverfehler", reasonCode: "owner_identity_failed", detail: "raw rust error")
        #expect(fixture.model.envelopeMessage(ownerIdentity, statusCode: 500) == JournalFirstRunCopy.thinkingFailed)

        let expectedCancel = JournalDevicesErrorEnvelope(error: "bad request", reasonCode: "cancel_failed", detail: "already finished")
        #expect(fixture.model.envelopeMessage(expectedCancel, statusCode: 400) == "already finished")

        let choiceError = JournalDevicesErrorEnvelope(error: "bad request", reasonCode: "owner_name_invalid", detail: "enter a plain name")
        #expect(fixture.model.envelopeMessage(choiceError, statusCode: 400) == "enter a plain name")
    }

    @Test func nonServerErrorsUseLocalizedOwnerCopyInsteadOfRawErrorDescription() {
        #expect(JournalSetupClientError.transport("raw tcp reset").localizedDescription == JournalCopy.connectionUnavailable())
        #expect(JournalSetupClientError.decoding.localizedDescription == JournalCopy.connectionInvalidResponse())
        #expect(JournalSetupClientError.wrongSchema.localizedDescription == JournalCopy.connectionInvalidResponse())
    }

}

struct FirstRunModelFixture {
    let model: JournalFirstRunModel
    let config: JournalAppConfig
    let windowModel: JournalWindowModel
    let setupRunner: FakeSetupRunner
    let initClient: FakeInitClient
    let browser: FakeBrowser
    let routeLog: RouteLog
    let mailbox: SetupMailboxStore
    let continuation: JournalSetupContinuationStore
    let stepAsides: StepAsideLog
    var openJournalCalls = 0
    var backupOpens = 0

    @MainActor var routes: [JournalFirstRunRoute] { routeLog.routes }
}

@MainActor
final class StepAsideLog {
    private(set) var count = 0
    func record() { count += 1 }
}

@MainActor
final class RouteLog {
    private(set) var routes: [JournalFirstRunRoute] = []

    func track(_ model: JournalFirstRunModel) {
        withObservationTracking {
            routes.append(model.route)
        } onChange: { [weak self, weak model] in
            Task { @MainActor in
                guard let self, let model else { return }
                self.track(model)
            }
        }
    }
}

@MainActor
final class FakeBrowser {
    private(set) var opened: [URL] = []
    let result: Bool

    init(result: Bool) {
        self.result = result
    }

    func open(_ url: URL) -> Bool {
        opened.append(url)
        return result
    }
}

@MainActor
func makeModel(
    trace: FirstRunTrace = FirstRunTrace(),
    config: JournalAppConfig? = nil,
    startResults: [Bool],
    probeResults: [JournalInitSetupProbe],
    probeErrors: [Error?] = [],
    trailingProbe: JournalInitSetupProbe = .complete,
    initClient injectedInitClient: (any JournalInitClienting)? = nil,
    setupError: Error? = nil,
    handoffStore: any JournalHandoffStoring = EmptyHandoffStore(),
    journalFileReader: any OnDiskJournalFileReading = FakeFirstRunJournalFileReader(),
    discoveryQualificationTimeout: TimeInterval = 1.0,
    fetchIdentity: JournalWindowModel.IdentityFetch? = nil,
    fetchDiskUsage: JournalWindowModel.DiskUsageFetch? = nil,
    onIdentityMark: JournalWindowModel.IdentityMarkObserver? = nil,
    opens: Bool = true,
    browserLink: @escaping @Sendable (String) async throws -> URL = { URL(string: "http://127.0.0.1:5015" + $0)! },
    browserPollInterval: Duration = .milliseconds(1),
    localSetupCapability: @escaping @Sendable () -> Bool = { false },
    loadSetupCopy: @escaping @Sendable () async -> JournalSetupCopy? = { nil },
    peer injectedPeer: (any JournalSetupPeerResolving)? = nil,
    setupClient: any JournalSetupClienting = SilentSetupClient(),
    identity: any JournalIdentityResolving = SilentIdentity(),
    mailbox injectedMailbox: SetupMailboxStore? = nil,
    continuation injectedContinuation: JournalSetupContinuationStore? = nil,
    supervisorIsLive: @escaping @MainActor (URL) -> Bool = { _ in false },
    didStartSupervisor: @escaping @MainActor (Bool) -> Void = { _ in },
    willStartSupervisor: @escaping @MainActor (URL) -> Void = { _ in },
    onStopSupervisor: (@Sendable () async -> Void)? = nil,
    externalSupervisorIsLive: @escaping @Sendable (URL) -> Bool = { _ in false },
    terminalServiceRunsJournal: @escaping @Sendable (URL) async -> Bool = { _ in false },
    refreshSleep: @escaping @Sendable () async -> Void = {
        try? await Task.sleep(for: .seconds(60))
    },
    attachWindow: Bool = true
) -> FirstRunModelFixture {
    let config = config ?? makeConfig()
    let supervisor = JournalSupervisor()
    let windowModel = JournalWindowModel(
        config: config,
        supervisor: supervisor,
        fetchIdentity: fetchIdentity ?? { _ in .unavailable },
        identityRetryPause: {},
        fetchDiskUsage: fetchDiskUsage ?? { _ in 0 },
        fetchHealth: { _, _ in .unknown(JournalDiagnostic(commandLabel: "health")) },
        fetchVersion: { _, _ in nil },
        appBuild: "67",
        onIdentityMark: onIdentityMark
    )
    let setupRunner = FakeSetupRunner(trace: trace, error: setupError)
    let fakeInitClient = FakeInitClient(
        trace: trace,
        probeResults: probeResults,
        probeErrors: probeErrors,
        trailingProbe: trailingProbe
    )
    let initClient = injectedInitClient ?? fakeInitClient
    let starts = StartSequence(trace: trace, results: startResults)
    let browser = FakeBrowser(result: opens)
    let peer = injectedPeer ?? SilentPeer()
    let mailbox = injectedMailbox ?? SetupMailboxStore(directory: makeIsolatedDirectory("mailbox"))
    let continuation = injectedContinuation ?? JournalSetupContinuationStore(
        directory: makeIsolatedDirectory("continuation")
    )
    let stepAsides = StepAsideLog()
    let model = JournalFirstRunModel(
        config: config,
        setupRunner: setupRunner,
        initClient: initClient,
        startSupervisor: { root in
            willStartSupervisor(root)
            let started = await starts.start(root: root)
            didStartSupervisor(started)
            return started
        },
        stopSupervisor: {
            await onStopSupervisor?()
            await trace.append("stop")
        },
        handoffStore: handoffStore,
        journalFileReader: journalFileReader,
        discoveryQualificationTimeout: discoveryQualificationTimeout,
        browserLink: browserLink,
        openURL: { browser.open($0) },
        browserPollInterval: browserPollInterval,
        windowModel: attachWindow ? windowModel : nil,
        supervisorIsLive: supervisorIsLive,
        externalSupervisorIsLive: externalSupervisorIsLive,
        terminalServiceRunsJournal: terminalServiceRunsJournal,
        loadSetupCopy: loadSetupCopy,
        localSetupCapability: localSetupCapability,
        peer: peer,
        stepAsideAfterHandoff: { stepAsides.record() },
        setupClient: setupClient,
        identity: identity,
        mailbox: mailbox,
        continuation: continuation,
        refreshSleep: refreshSleep
    )
    let routeLog = RouteLog()
    routeLog.track(model)
    return FirstRunModelFixture(
        model: model,
        config: config,
        windowModel: windowModel,
        setupRunner: setupRunner,
        initClient: fakeInitClient,
        browser: browser,
        routeLog: routeLog,
        mailbox: mailbox,
        continuation: continuation,
        stepAsides: stepAsides
    )
}

private func makeIsolatedDirectory(_ name: String) -> URL {
    let url = FileManager.default.temporaryDirectory
        .appendingPathComponent("journal-first-run-\(name)-\(UUID().uuidString)", isDirectory: true)
    try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url
}

@MainActor
func makeConfig() -> JournalAppConfig {
    let suiteName = "app.solstone.journal.first-run.\(UUID().uuidString)"
    let defaults = UserDefaults(suiteName: suiteName)!
    defaults.removePersistentDomain(forName: suiteName)
    return JournalAppConfig(defaults: defaults, loginItemManager: FirstRunFakeLoginItemManager())
}

private func makeTemporaryDirectory() throws -> URL {
    let url = FileManager.default.temporaryDirectory
        .appendingPathComponent("journal-first-run-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url
}

private func defaultJournalRoot() -> URL {
    FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent("journal", isDirectory: true)
        .standardizedFileURL
}

private func loadQualifiedSetupCopy() throws -> JournalSetupCopy {
    let url = URL(filePath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .appendingPathComponent("JournalRuntimeTests/Fixtures/setup-copy.json")
    return try JournalSetupCopy.decodeQualified(Data(contentsOf: url))
}

@MainActor
private final class QualifiedPeer: JournalSetupPeerResolving {
    func resolve() -> URL? { URL(fileURLWithPath: "/Applications/Solstone.app") }
    func verify(_ url: URL) async -> Bool {
        _ = url
        return true
    }
    func launch(_ url: URL) async throws {}
}

private func discoveryHandoff(root: URL) -> JournalHandoff {
    handoff(root: root, provenance: JournalHandoffProvenance.observerDiscovery)
}

private func migrationHandoff(root: URL) -> JournalHandoff {
    handoff(root: root, provenance: JournalHandoffProvenance.bundledMigration)
}

private func handoff(root: URL, provenance: String) -> JournalHandoff {
    JournalHandoff(
        journalRootPath: root.path,
        observerName: "desk journal",
        provenance: provenance,
        timestamp: Date(timeIntervalSince1970: 1_800_000_000)
    )
}

private func stallUntilCancelled<T>(_ value: T) async -> T {
    while !Task.isCancelled {
        try? await Task.sleep(for: .milliseconds(10))
    }
    return value
}

actor FirstRunTrace {
    private var events: [String] = []

    func append(_ event: String) {
        events.append(event)
    }

    func snapshot() -> [String] {
        events
    }
}

final class StartSequence: @unchecked Sendable {
    private let trace: FirstRunTrace
    private let lock = NSLock()
    private var results: [Bool]

    init(trace: FirstRunTrace, results: [Bool]) {
        self.trace = trace
        self.results = results
    }

    func start(root: URL) async -> Bool {
        _ = root
        await trace.append("supervisor")
        return lock.withLock {
            results.isEmpty ? true : results.removeFirst()
        }
    }
}

final class FakeSetupRunner: JournalSetupRunning, @unchecked Sendable {
    private let trace: FirstRunTrace
    private let error: Error?
    private let lock = NSLock()
    private var roots: [URL] = []
    private var skipFlags: [Bool] = []
    @MainActor var warnings: [JournalSetupProgressEvent] = []
    @MainActor var beforeReturn: (@MainActor @Sendable () async throws -> Void)?
    @MainActor var afterFailureEvent: (@MainActor @Sendable () -> Void)?

    var calls: Int { lock.withLock { roots.count } }
    var rootsSnapshot: [URL] { lock.withLock { roots } }
    var skipModelInstallFlags: [Bool] { lock.withLock { skipFlags } }

    init(trace: FirstRunTrace, error: Error? = nil) {
        self.trace = trace
        self.error = error
    }

    func run(
        journalRoot: URL,
        skipService: Bool,
        skipModelInstall: Bool,
        force: Bool,
        progress: @escaping @Sendable (JournalSetupProgressEvent) async -> Void
    ) async throws -> JournalSetupResult {
        _ = skipService
        lock.withLock {
            roots.append(journalRoot.standardizedFileURL)
            skipFlags.append(skipModelInstall)
        }
        if force {
            #expect(skipService && skipModelInstall)
            await trace.append("bind:" + journalRoot.standardizedFileURL.lastPathComponent)
        } else {
            await trace.append("setup")
        }
        if let error, calls == 1 {
            if case .setupFailed(let code, let message, _) = error as? JournalSetupRunnerError {
                await progress(.stepFailed(step: "prepare", errorCode: code, message: message))
                await afterFailureEvent?()
            }
            throw error
        }
        await progress(.stepStarted(step: "prepare", index: 1, total: 1))
        for event in await warnings { await progress(event) }
        await progress(.completed(status: "ok"))
        try await beforeReturn?()
        return try JournalSetupResult(runtime: makeRuntime(), stdoutTail: "", renderedLog: "setup ok")
    }
}

final class FakeInitClient: JournalInitClienting, @unchecked Sendable {
    private let trace: FirstRunTrace
    private let lock = NSLock()
    private var probeResults: [JournalInitSetupProbe]
    private var probeErrors: [Error?]
    private let trailingProbe: JournalInitSetupProbe

    init(
        trace: FirstRunTrace,
        probeResults: [JournalInitSetupProbe],
        probeErrors: [Error?] = [],
        trailingProbe: JournalInitSetupProbe = .complete
    ) {
        self.trace = trace
        self.probeResults = probeResults
        self.probeErrors = probeErrors
        self.trailingProbe = trailingProbe
    }

    func probeSetupComplete() async throws -> JournalInitSetupProbe {
        await trace.append("probe")
        let next: Result<JournalInitSetupProbe, Error> = lock.withLock {
            if !probeErrors.isEmpty, let error = probeErrors.removeFirst() {
                return .failure(error)
            }
            return .success(probeResults.isEmpty ? trailingProbe : probeResults.removeFirst())
        }
        return try next.get()
    }
}

/// Reports incomplete until `finish()`, counting probes, so a test can act while the app waits.
actor ProbeGate: JournalInitClienting {
    private(set) var calls = 0
    private var done = false
    private var waiters: [(Int, CheckedContinuation<Void, Never>)] = []

    func probeSetupComplete() async throws -> JournalInitSetupProbe {
        calls += 1
        let ready = waiters.filter { calls >= $0.0 }
        waiters.removeAll { calls >= $0.0 }
        ready.forEach { $0.1.resume() }
        return done ? .complete : .incomplete
    }

    func waitForCalls(_ count: Int) async {
        if calls >= count { return }
        await withCheckedContinuation { waiters.append((count, $0)) }
    }

    func finish() {
        done = true
    }
}

final class IdentityMarkSpy: @unchecked Sendable {
    private let lock = NSLock()
    private var marks: [JournalMark] = []

    func append(_ mark: JournalMark) {
        lock.withLock { marks.append(mark) }
    }

    func snapshot() -> [JournalMark] {
        lock.withLock { marks }
    }
}

struct EmptyHandoffStore: JournalHandoffStoring {
    func load() throws -> JournalHandoff? { nil }
    func consume() throws {}
}

final class FakeFirstRunHandoffStore: JournalHandoffStoring, @unchecked Sendable {
    private let lock = NSLock()
    private var handoff: JournalHandoff?
    private var loadError: Error?
    private var consumes = 0

    var consumeCount: Int { lock.withLock { consumes } }

    init(handoff: JournalHandoff? = nil, loadError: Error? = nil) {
        self.handoff = handoff
        self.loadError = loadError
    }

    func load() throws -> JournalHandoff? {
        try lock.withLock {
            if let loadError {
                throw loadError
            }
            return handoff
        }
    }

    func setHandoff(_ handoff: JournalHandoff?) {
        lock.withLock {
            self.handoff = handoff
            self.loadError = nil
        }
    }

    func setLoadError(_ error: Error?) {
        lock.withLock {
            self.loadError = error
        }
    }

    func consume() throws {
        lock.withLock {
            consumes += 1
            handoff = nil
            loadError = nil
        }
    }
}

final class FakeFirstRunJournalFileReader: OnDiskJournalFileReading, @unchecked Sendable {
    var directories: Set<String> = []
    var files: Set<String> = []
    var directoryEntries: [String: [String]] = [:]
    var directoryStalls: Set<String> = []

    func directoryExists(_ path: String) async -> Bool {
        if directoryStalls.contains(path) {
            return await stallUntilCancelled(false)
        }
        return directories.contains(path)
    }

    func fileExists(_ path: String) async -> Bool {
        files.contains(path) || directories.contains(path)
    }

    func contentsOfDirectory(_ path: String) async -> [String] {
        directoryEntries[path] ?? []
    }
}

enum FakeHandoffLoadError: Error {
    case corrupt
}

@MainActor
private final class FirstRunFakeLoginItemManager: LoginItemManaging {
    var status: SMAppService.Status = .notRegistered

    func register() throws {}
    func unregister() throws {}
    func unregisterAwaitingCompletion() async throws {}
}

private actor CancellationAwareSetupRunner: JournalSetupRunning {
    private(set) var entered = false
    private(set) var cancelled = false
    private let entry = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))

    func waitUntilEntered() async {
        if entered { return }
        for await _ in entry.stream { return }
    }

    func run(
        journalRoot: URL,
        skipService: Bool,
        skipModelInstall: Bool,
        force: Bool,
        progress: @escaping @Sendable (JournalSetupProgressEvent) async -> Void
    ) async throws -> JournalSetupResult {
        _ = skipModelInstall
        entered = true
        entry.continuation.yield(())
        entry.continuation.finish()
        do {
            try await Task.sleep(for: .seconds(120))
        } catch {
            cancelled = true
            throw error
        }
        throw CancellationError()
    }
}

@MainActor
final class SilentPeer: JournalSetupPeerResolving {
    func resolve() -> URL? { nil }
    func verify(_ url: URL) async -> Bool { false }
    func launch(_ url: URL) async throws {}
}

final class SilentSetupClient: JournalSetupClienting, @unchecked Sendable {
    func state() async throws -> JournalSetupState {
        throw JournalSetupClientError.decoding
    }

    func perform(_ action: JournalSetupAction) async throws -> JournalSetupState {
        throw JournalSetupClientError.decoding
    }

    func networkStatus() async throws -> JournalNetworkStatus {
        JournalNetworkStatus(caFingerprint: nil, instanceID: nil)
    }
}

final class SilentIdentity: JournalIdentityResolving, @unchecked Sendable {
    func resolveIdentity(baseURL: String) async -> JournalIdentityResolution { .absent }
}
