// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import AppKit
import Foundation
@testable import JournalMarkKit
import JournalRuntime
import JournalRuntimeTestSupport
import os
import ServiceManagement
@testable import SetupChrome
import SolstoneCore
import SwiftUI
import Testing
@testable import UpdateKit
@testable import journal

private struct PseudoReport: Encodable {
    struct Entry: Encodable {
        let id: String
        let scope: String
        let text: String
    }

    var canaries: [String: Bool] = [:]
    var scenarios: [String] = []
    var renders: [String] = []
    var entries: [Entry] = []

    mutating func record(_ id: String, _ text: String, scope: String = "ui") {
        entries.append(Entry(id: id, scope: scope, text: text))
    }

    mutating func markScenario(_ name: String) {
        if !scenarios.contains(name) {
            scenarios.append(name)
        }
    }
}

@Suite("PseudoLocaleTests")
@MainActor
struct PseudoLocaleTests {
    private let windowSize = CGSize(width: 800, height: 560)
    private let setupSize = CGSize(width: 880, height: 580)
    private let devicesPaneSize = CGSize(width: 560, height: 520)
    private let pairingSheetSize = CGSize(width: 460, height: 720)
    private let revokeSheetSize = CGSize(width: 380, height: 240)
    private let fixedDate = Date(timeIntervalSince1970: 1_790_190_000)
    private let denver = TimeZone(identifier: "America/Denver")!

    @Test(.enabled(if: ProcessInfo.processInfo.environment["SOLSTONE_PSEUDO_LOCALE"] == "1"))
    func runPseudoLocaleSweep() async throws {
        _ = NSApplication.shared
        JournalMarkFont.register()

        let env = ProcessInfo.processInfo.environment
        let reportPath = try #require(env["SOLSTONE_PSEUDO_LOCALE_REPORT"])
        let pngDir = URL(fileURLWithPath: try #require(env["SOLSTONE_PSEUDO_LOCALE_PNG_DIR"]), isDirectory: true)
        try FileManager.default.createDirectory(at: pngDir, withIntermediateDirectories: true)
        let setupCopy = try loadPseudoSetupCopy(env: env)
        let background = SunArcBackgroundView(fixedDate: fixedDate, timeZone: denver)

        var report = PseudoReport()
        var tempDirs: [URL] = []
        var defaultsSuites: [String] = []
        defer {
            for dir in tempDirs { try? FileManager.default.removeItem(at: dir) }
            for suite in defaultsSuites { UserDefaults(suiteName: suite)?.removePersistentDomain(forName: suite) }
        }

        func makeTempDir() throws -> URL {
            let url = FileManager.default.temporaryDirectory
                .appendingPathComponent("journal-pseudo-fx-\(UUID().uuidString)", isDirectory: true)
            try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
            tempDirs.append(url)
            return url
        }

        func makeConfig(configured: Bool) throws -> JournalAppConfig {
            let suite = "app.solstone.journal.pseudo.\(UUID().uuidString)"
            defaultsSuites.append(suite)
            let defaults = UserDefaults(suiteName: suite)!
            defaults.removePersistentDomain(forName: suite)
            let config = JournalAppConfig(defaults: defaults, loginItemManager: PseudoLoginItemManager())
            if configured {
                config.journalRoot = try makeTempDir()
            }
            return config
        }

        func makeUpdateController() -> UpdateController {
            let suite = "app.solstone.journal.pseudo.updates.\(UUID().uuidString)"
            defaultsSuites.append(suite)
            let defaults = UserDefaults(suiteName: suite)!
            return UpdateController(
                feedURL: "https://updates.solstone.app/solstone-journal-macos/appcast.xml",
                publicKey: Data(repeating: 0, count: 32).base64EncodedString(),
                log: Logger.updates,
                errorDomain: "app.solstone.journal.pseudo.updates",
                defaults: defaults
            ) { _, _ in PseudoUpdater() }
        }

        func isPseudoMarked(_ value: String) -> Bool {
            value.contains("⟦") && value.contains("⟧")
        }

        func recordRender<V: View>(_ view: V, size: CGSize, to filename: String, appearance: NSAppearance.Name = .aqua) async throws {
            try await JournalSnapshotTests.render(
                view.frame(width: size.width, height: size.height),
                size: size,
                outputDir: pngDir,
                appearance: appearance,
                validateContent: true,
                to: filename
            )
            report.renders.append(filename)
        }

        // 1. Five-bundle en-XA canaries.
        let runtimeCanary = JournalCopy.appJournal()
        report.canaries["JournalRuntime"] = isPseudoMarked(runtimeCanary)
        report.markScenario("canary.JournalRuntime")
        report.record("canary.JournalRuntime", runtimeCanary)

        let markKitCanary = JournalMarkKit.UICopy.JOURNAL_MARK_CONFIRMED_LINE
        report.canaries["JournalMarkKit"] = isPseudoMarked(markKitCanary)
        report.markScenario("canary.JournalMarkKit")
        report.record("canary.JournalMarkKit", markKitCanary)

        let setupChromeCanary = SetupChrome.MacStrings.macos_setupscreenframe_screen()
        report.canaries["SetupChrome"] = isPseudoMarked(setupChromeCanary)
        report.markScenario("canary.SetupChrome")
        report.record("canary.SetupChrome", setupChromeCanary)

        let coreCanary = SolstoneLogSubsystem.displayName(for: SolstoneLogSubsystem.observer)
        report.canaries["SolstoneCore"] = isPseudoMarked(coreCanary)
        report.markScenario("canary.SolstoneCore")
        report.record("canary.SolstoneCore", coreCanary)

        let updatesCopy = UpdatesCopy(provider: .journal)
        let updateCanary = updatesCopy.tabTitle
        report.canaries["UpdateKit"] = isPseudoMarked(updateCanary)
        report.markScenario("canary.UpdateKit")
        report.record("canary.UpdateKit", updateCanary)

        // 2. Programmatic copy probes across all Journal string families.
        let docOne = JournalCopy.eventsDoctorSummary(1, "0", "0", "0")
        let docOther = JournalCopy.eventsDoctorSummary(2, "1", "1", "0")
        report.markScenario("plural.doctorSummary.one")
        report.markScenario("plural.doctorSummary.other")
        report.record("plural.doctorSummary.one", docOne)
        report.record("plural.doctorSummary.other", docOther)

        let fxFolderURL = URL(fileURLWithPath: "/tmp/FxFolder")
        for (idx, value) in JournalFirstRunCopy.all.enumerated() {
            if value.contains("{n}") {
                report.record("firstRunCopy.\(idx)", JournalFirstRunCopy.stepProgress(1))
            } else if value.contains("{path}") {
                report.record("firstRunCopy.\(idx)", JournalFirstRunCopy.goBack(to: fxFolderURL))
            } else {
                report.record("firstRunCopy.\(idx)", value)
            }
        }
        for (idx, value) in [
            JournalLocationCopy.showInFinder,
            JournalLocationCopy.startNewJournal,
            JournalLocationCopy.startNewJournalHelp,
            JournalLocationCopy.startNewJournalConfirmTitle,
            JournalLocationCopy.startNewJournalConfirm(current: fxFolderURL),
            JournalLocationCopy.otherJournals,
            JournalLocationCopy.switchToJournal,
            JournalLocationCopy.switchConfirmTitle(target: fxFolderURL),
            JournalLocationCopy.switchConfirm(current: fxFolderURL),
            JournalLocationCopy.shared(JournalBackupShare(place: .hosted(prefix: "fx-path"), other: fxFolderURL)) ?? "",
            JournalLocationCopy.newJournalHostedShare,
            JournalLocationCopy.sameMarkTemplate,
            JournalLocationCopy.leaveSetupConfirm,
            JournalLocationCopy.switchButton,
            JournalLocationCopy.cancel,
        ].enumerated() {
            report.record("locationCopy.\(idx)", value)
        }
        for (label, value) in [
            ("name.label", JournalCopy.setupNameLabel()),
            ("name.placeholder", JournalCopy.setupNamePlaceholder()),
            ("name.help", JournalCopy.setupNameHelp()),
            ("name.errorRequired", JournalCopy.setupNameErrorRequired()),
            ("name.errorInvalid", JournalCopy.setupNameErrorInvalid()),
            ("admin.missing", JournalAdminTerminal.failureMessage(for: JournalAdminTerminal.AdminTerminalError.terminalMissing)),
            ("admin.generic", JournalAdminTerminal.failureMessage(for: URLError(.unknown))),
            ("network.home", JournalCopy.devicesNetworkHome()),
            ("network.local", JournalCopy.devicesNetworkLocal()),
        ] {
            report.record("newCopy.\(label)", value)
        }
        for (idx, value) in [
            DevicesCopy.paneTitle,
            DevicesCopy.yourDevicesHeader,
            DevicesCopy.peerJournalsHeader,
            DevicesCopy.loading,
            DevicesCopy.emptyTitle,
            DevicesCopy.emptyBody,
            DevicesCopy.notRunningTitle,
            DevicesCopy.notRunningBody,
            DevicesCopy.notReadyTitle,
            DevicesCopy.notReadyBody,
            DevicesCopy.tryAgain,
            DevicesCopy.addDevice,
            DevicesCopy.unnamedDevice,
            DevicesCopy.unnamedJournal,
            DevicesCopy.remove,
            DevicesCopy.revokeFailed,
            DevicesCopy.cancel,
            DevicesCopy.pairingTitle,
            DevicesCopy.pairingOpening,
            DevicesCopy.pairingInstructions,
            DevicesCopy.pairingLinkLabel,
            DevicesCopy.copyLink,
            DevicesCopy.copied,
            DevicesCopy.pairingCode,
            DevicesCopy.linkExpiredTitle,
            DevicesCopy.linkExpiredBody,
            DevicesCopy.openFreshLink,
            DevicesCopy.pairingFailedTitle,
            DevicesCopy.close,
            DevicesCopy.localNetworkClosed,
            DevicesCopy.localNetworkClosedNote,
            DevicesCopy.localNetworkClosingNote,
            DevicesCopy.localNetworkFailed,
            DevicesCopy.localNetworkNotReachable,
            DevicesCopy.localNetworkOpen,
            DevicesCopy.localNetworkOpenCta,
            DevicesCopy.pairingLocalNetworkClosedTitle,
            DevicesCopy.pairingLocalNetworkClosedBody,
            DevicesCopy.revokeTitle("FxPhone"),
            DevicesCopy.revokeBody("FxPhone", detail: "FxFolder"),
            DevicesCopy.countdown(seconds: 65),
        ].enumerated() {
            report.record("devicesCopy.\(idx)", value)
        }
        report.markScenario("devices.notReady")
        report.record("devices.notReady.body", DevicesCopy.notReadyBody)
        report.record("devices.modelStatus.409", JournalCopy.devicesModelStatus("409"))

        for (idx, value) in [
            UICopy.JOURNAL_CHILD_BREAKER_TRIPPED,
            UICopy.JOURNAL_CHILD_CONTAINMENT_UNRESOLVED,
            UICopy.JOURNAL_MATERIALIZE_FAILED,
            UICopy.JOURNAL_SPAWN_BLOCKED_PORTS,
            UICopy.JOURNAL_DRIVE_CANNOT_RUN,
            UICopy.JOURNAL_SPAWN_PORT_CHECK_FAILED,
            UICopy.JOURNAL_SPAWN_PORT_HELD_ELSEWHERE,
            UICopy.JOURNAL_SPAWN_BLOCKED_LEGACY_SERVICE,
            UICopy.JOURNAL_SPAWN_SERVICE_CHECK_FAILED,
            UICopy.JOURNAL_READINESS_TIMEOUT,
            UICopy.JOURNAL_SETUP_NEEDED_BEFORE_UPGRADE,
            UICopy.INSTALLER_READINESS_GATE_FAILED,
            UICopy.installerVerifyIntegrityWarning(library: "fx-lib"),
        ].enumerated() {
            report.record("uiCopy.\(idx)", value)
        }

        report.markScenario("admin.terminal.menu")
        report.record("admin.terminal.menuItemTitle", JournalAdminTerminal.menuItemTitle)
        report.markScenario("admin.terminal.failure")
        report.record("admin.terminal.failureTitle", JournalAdminTerminal.failureTitle)

        report.markScenario("updates.journal")
        for (label, value) in [
            ("tabTitle", updatesCopy.tabTitle),
            ("checkingTitle", updatesCopy.checkingTitle),
            ("errorTitle", updatesCopy.errorTitle),
            ("errorMessage", updatesCopy.errorMessage()),
            ("unavailableSubtitle", updatesCopy.unavailableSubtitle),
            ("actionCheckNow", updatesCopy.actionCheckNow),
            ("actionInstall", updatesCopy.actionInstall),
            ("actionRelaunchToInstall", updatesCopy.actionRelaunchToInstall),
            ("updateAvailableSubtitle", updatesCopy.updateAvailableSubtitle(version: "9.9.9")),
            ("readyToInstallSubtitle", updatesCopy.readyToInstallSubtitle),
            ("stagedReadySubtitle", updatesCopy.stagedReadySubtitle),
            ("privacyFootnote", updatesCopy.privacyFootnote),
        ] {
            report.record("updates.\(label)", value)
        }

        for (label, value) in [
            ("handoffChoice", JournalCopy.setupHandoffChoice()),
            ("handoffLocked", JournalCopy.setupHandoffLocked()),
            ("handoffLater", JournalCopy.setupHandoffLater()),
            ("handoffDismiss", JournalCopy.setupHandoffDismiss()),
            ("handoffDismissFailed", JournalCopy.setupHandoffDismissFailed()),
        ] {
            report.record("setup.\(label)", value)
        }

        // 3. Window title configurator (catches hardcoded "journal").
        let probeWindow = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 800, height: 560),
            styleMask: [.titled, .closable, .resizable],
            backing: .buffered,
            defer: false
        )
        JournalSetupWindowConfigurator.apply(setupShowing: true, to: probeWindow)
        report.markScenario("window.title.setup")
        report.record("window.title.setup", probeWindow.title)
        JournalSetupWindowConfigurator.apply(setupShowing: false, to: probeWindow)
        report.markScenario("window.title.home")
        report.record("window.title.home", probeWindow.title)

        // 4. Devices model row detail lines (exercises real Rust network wire values "home", "local", and unknown).
        let now = Date(timeIntervalSince1970: 1_785_585_630)
        let devicesRows = [
            DeviceRow(displayLabel: "FxPhone", deviceLabel: "FxPhone", role: "phone", network: "home", pairedAt: nil, lastSeenAt: nil, fingerprint: "fx-phone-1"),
            DeviceRow(displayLabel: "FxLaptop", deviceLabel: "FxLaptop", role: "phone", network: "local", pairedAt: "2026-08-01T12:00:00Z", lastSeenAt: "2026-08-01T12:00:00Z", fingerprint: "fx-phone-2"),
            DeviceRow(displayLabel: "FxPeer", role: "peer", network: "fx-reason-alpha", pairedAt: nil, lastSeenAt: "2026-08-01T12:00:00Z", fingerprint: "fx-peer-1"),
        ]
        let devicesModel = JournalDevicesModel(client: PseudoDevicesClient(devices: devicesRows), copyToClipboard: { _ in })
        devicesModel.devices = devicesRows
        devicesModel.loadState = .loaded
        devicesModel.markPresentation = .mark(.uiTestSample)
        report.markScenario("devices.network.home")
        report.record("devices.detail.home", devicesModel.detailLine(for: devicesRows[0], now: now), scope: "device_detail")
        report.markScenario("devices.network.local")
        report.record("devices.detail.local", devicesModel.detailLine(for: devicesRows[1], now: now), scope: "device_detail")
        report.markScenario("devices.network.unknown")
        report.record("devices.detail.unknown", devicesModel.detailLine(for: devicesRows[2], now: now), scope: "device_detail")

        // 5. Setup chrome download rows.
        report.markScenario("setup.copy.downloads")
        let downloadingJob = JournalSetupState.Job(state: .downloading, attemptID: "fx-att-1", bytesDone: 500_000_000, bytesTotal: 1_500_000_000)
        if let row = JournalSetupChrome.thinkingDownloadRow(
            job: downloadingJob,
            copy: setupCopy.downloads,
            thinkingFailure: nil,
            operationError: .none,
            canCancel: true,
            locked: false,
            downloadLabel: { _ in setupCopy.downloads.idle }
        ) {
            report.record("setupChrome.thinking.name", row.name)
            if let detail = row.detail { report.record("setupChrome.thinking.detail", detail) }
            if let actionTitle = row.actionTitle { report.record("setupChrome.thinking.action", actionTitle) }
        }

        // 6. Setup copy name == nil fallback probe (catches hardcoded English fallbacks).
        var setupCopyNoName = setupCopy
        setupCopyNoName.name = nil
        let markProposedState = JournalSetupState(
            schema: "solstone.setup-state.v1",
            journalPath: "/tmp/FxFolder",
            done: false,
            identity: .init(name: "", confirmed: false, hasValidName: false),
            remainingRequiredSteps: ["name", "mark"],
            mark: .init(render: .uiTestSample, state: .proposed, proposalID: "fx-prop-1"),
            thinking: .init(choice: nil, saved: false, capability: .ok, downloadBytes: 1_500_000_000),
            downloads: .init(
                speech: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil),
                thinking: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil)
            )
        )
        let noNameFixture = makeModel(startResults: [], probeResults: [])
        noNameFixture.model.applySnapshotState(route: .ritual(.mark), setupState: markProposedState, setupCopy: setupCopyNoName, ownerNameInput: "")
        report.markScenario("setup.copy.name_nil")
        let startFailedEnvelope = JournalDevicesErrorEnvelope(error: JournalCopy.devicesNotReadyTitle(), reasonCode: "start_failed", detail: "raw join panic")
        if let mapped = noNameFixture.model.envelopeMessage(startFailedEnvelope) {
            report.record("setup.envelope.startFailed", mapped)
        }
        let linkIdentityEnvelope = JournalDevicesErrorEnvelope(error: JournalCopy.devicesNotReadyTitle(), reasonCode: "link_identity_error", detail: "/tmp/FxFolder permission denied")
        if let mapped = noNameFixture.model.envelopeMessage(linkIdentityEnvelope) {
            report.record("setup.envelope.linkIdentity", mapped)
        }
        await noNameFixture.model.commitDisplayedMark()
        if let nameFailure = noNameFixture.model.nameFailure {
            report.record("setup.nameNil.errorRequired", nameFailure)
        }
        try await recordRender(
            JournalFirstRunView(model: noNameFixture.model, minSize: setupSize, background: background),
            size: setupSize,
            to: "xa-setup-mark-name-nil.png"
        )

        // 7. Refusal state + errorMessage visibility.
        let refusalFixture = makeModel(startResults: [], probeResults: [], opens: false)
        refusalFixture.model.applySnapshotState(
            route: .ritual(.welcome),
            setupCopy: setupCopy,
            handoffRefusal: JournalSetupRefusalResolution(handoffID: UUID(), journalRootPath: "/tmp/FxFolder", reason: .heldPairing),
            errorMessage: LocalHTTPError.linkFailed.localizedDescription
        )
        try await recordRender(
            JournalFirstRunView(model: refusalFixture.model, minSize: setupSize, background: background),
            size: setupSize,
            to: "xa-setup-refusal-held.png"
        )

        // 8. Settings window panes (all 7 panes + key error/attention states).
        let runningSup = try await makeRunningSupervisor(root: try makeTempDir())
        let configuredCfg = try makeConfig(configured: true)
        let windowModel = JournalWindowModel(
            config: configuredCfg,
            supervisor: runningSup,
            fetchIdentity: { _ in .mark(.uiTestSample) },
            fetchDiskUsage: { _ in 1_234_567 },
            fetchHealth: { _, _ in .unknown(JournalDiagnostic(commandLabel: "fx-health")) },
            fetchVersion: { _, _ in "1.2.3" },
            appBuild: "67"
        )
        windowModel.identityRead = .mark(.uiTestSample)
        windowModel.diskUsageBytes = 1_234_567
        windowModel.healthDisplay = .healthy
        windowModel.journalVersion = "1.2.3"
        report.markScenario("about.block")
        report.record("about.block", windowModel.aboutBlock, scope: "about_tech")

        let updateController = makeUpdateController()
        let firstRunForJournal = makeModel(config: configuredCfg, startResults: [], probeResults: [])

        for (name, pane) in [
            ("home-running", JournalPane.home),
            ("journal", .journal),
            ("run-state-running", .runState),
            ("devices", .devices),
            ("backup", .backup),
            ("startup", .startup),
            ("updates", .updates),
        ] {
            windowModel.selectedPane = pane
            try await recordRender(
                ZStack {
                    background
                    JournalSettingsWindow(model: windowModel, updateController: updateController, firstRunModel: firstRunForJournal.model, openURL: { _ in true })
                },
                size: windowSize,
                to: "xa-window-\(name).png"
            )
        }

        // Home stopped, blocked, unconfigured, update-available, localAccessFailure.
        let stoppedSup = JournalSupervisor()
        stoppedSup.applyRuntimeStatus(.stoppedByUser)
        let stoppedModel = JournalWindowModel(
            config: try makeConfig(configured: true),
            supervisor: stoppedSup,
            fetchIdentity: { _ in .mark(.uiTestSample) },
            fetchDiskUsage: { _ in 0 },
            fetchHealth: { _, _ in .unknown(JournalDiagnostic(commandLabel: "fx-health")) },
            fetchVersion: { _, _ in nil },
            appBuild: "67"
        )
        stoppedModel.identityRead = .mark(.uiTestSample)
        stoppedModel.selectedPane = .home
        try await recordRender(
            ZStack {
                background
                JournalSettingsWindow(model: stoppedModel, updateController: updateController, openURL: { _ in true })
            },
            size: windowSize,
            to: "xa-window-home-stopped.png"
        )

        let unconfiguredModel = JournalWindowModel(
            config: try makeConfig(configured: false),
            supervisor: JournalSupervisor(),
            fetchIdentity: { _ in .uncommitted },
            fetchDiskUsage: { _ in 0 },
            fetchHealth: { _, _ in .unknown(JournalDiagnostic(commandLabel: "fx-health")) },
            fetchVersion: { _, _ in nil },
            appBuild: "67"
        )
        unconfiguredModel.selectedPane = .home
        try await recordRender(
            ZStack {
                background
                JournalSettingsWindow(model: unconfiguredModel, updateController: updateController, openURL: { _ in true })
            },
            size: windowSize,
            to: "xa-window-home-unconfigured.png"
        )

        let blockedSup = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makePseudoRuntime())),
            runner: MockSupervisedChildRunner(startError: SupervisedJournalRunnerError.gateBlocked(.portConflict(JournalDiagnostic(commandLabel: "fx-gate", outputExcerpt: "fx-err-01")))),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(blockedSup)
        _ = await blockedSup.start(journalRoot: try makeTempDir())
        let blockedModel = JournalWindowModel(
            config: try makeConfig(configured: true),
            supervisor: blockedSup,
            fetchIdentity: { _ in .mark(.uiTestSample) },
            fetchDiskUsage: { _ in 0 },
            fetchHealth: { _, _ in .unknown(JournalDiagnostic(commandLabel: "fx-health")) },
            fetchVersion: { _, _ in nil },
            appBuild: "67"
        )
        blockedModel.identityRead = .mark(.uiTestSample)
        blockedModel.selectedPane = .runState
        try await recordRender(
            ZStack {
                background
                JournalSettingsWindow(model: blockedModel, updateController: updateController, openURL: { _ in true })
            },
            size: windowSize,
            to: "xa-window-run-state-blocked.png"
        )

        // Update attention states on Home and Updates.
        updateController.applyDebugFixture(
            activity: .idle,
            availableUpdate: .init(version: "9.9.9", releaseNotes: nil),
            lastCheck: .init(checkedAt: fixedDate, outcome: .found),
            deferredInstallIntent: nil
        )
        windowModel.selectedPane = .home
        try await recordRender(
            ZStack {
                background
                JournalSettingsWindow(model: windowModel, updateController: updateController, openURL: { _ in true })
            },
            size: windowSize,
            to: "xa-window-home-update-available.png"
        )
        windowModel.selectedPane = .updates
        try await recordRender(
            ZStack {
                background
                JournalSettingsWindow(model: windowModel, updateController: updateController, openURL: { _ in true })
            },
            size: windowSize,
            to: "xa-window-updates-available.png"
        )

        // 9. Devices pane states + RevokeConfirmSheet + Pairing window states.
        try await recordRender(
            JournalDevicesPane(model: devicesModel)
                .padding(24)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: devicesPaneSize,
            to: "xa-devices-loaded.png"
        )

        let emptyDevices = JournalDevicesModel(client: PseudoDevicesClient(devices: []), copyToClipboard: { _ in })
        emptyDevices.loadState = .empty
        emptyDevices.localNetworkStatus = LocalNetworkStatus(open: false, listeningOn: "this_pc")
        try await recordRender(
            JournalDevicesPane(model: emptyDevices)
                .padding(24)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: devicesPaneSize,
            to: "xa-devices-empty-closed.png"
        )

        let notRunningDevices = JournalDevicesModel(client: PseudoDevicesClient(devices: []), copyToClipboard: { _ in })
        notRunningDevices.loadState = .notRunning
        try await recordRender(
            JournalDevicesPane(model: notRunningDevices)
                .padding(24)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: devicesPaneSize,
            to: "xa-devices-not-running.png"
        )

        let notReadyDevices = JournalDevicesModel(client: PseudoDevicesClient(devices: []), copyToClipboard: { _ in })
        notReadyDevices.loadState = .notReady
        try await recordRender(
            JournalDevicesPane(model: notReadyDevices)
                .padding(24)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: devicesPaneSize,
            to: "xa-devices-not-ready.png"
        )

        try await recordRender(
            RevokeConfirmSheet(model: devicesModel, row: devicesRows[0])
                .background(Color(nsColor: .windowBackgroundColor)),
            size: revokeSheetSize,
            to: "xa-devices-revoke-confirm.png"
        )

        let pairingModel = JournalDevicesModel(client: PseudoDevicesClient(devices: []), copyToClipboard: { _ in })
        pairingModel.isPairingPresented = true
        pairingModel.markPresentation = .mark(.uiTestSample)
        let pairLink = "https://fx-journal.example/pair/fx-nonce-1"
        pairingModel.pairingNow = .seconds(40)
        pairingModel.pairingState = .open(link: pairLink, qr: try JournalQRImage.make(from: pairLink), deadline: .seconds(125), nonce: "fx-nonce-1")
        try await recordRender(
            JournalPairingWindow(model: pairingModel)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: pairingSheetSize,
            to: "xa-pairing-open.png"
        )

        pairingModel.pairingState = .paired(device: NonceStatusResponse.Device(cid: "fx-cid-1", displayLabel: "FxPhone"), relay: true)
        pairingModel.pairedUnpairState = .failed
        try await recordRender(
            JournalPairingWindow(model: pairingModel)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: pairingSheetSize,
            to: "xa-pairing-paired-relay-unpair-failed.png"
        )

        pairingModel.pairingState = .expired(previousLink: pairLink)
        try await recordRender(
            JournalPairingWindow(model: pairingModel)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: pairingSheetSize,
            to: "xa-pairing-expired.png"
        )

        pairingModel.localNetworkStatus = LocalNetworkStatus(open: false, listeningOn: "this_pc")
        pairingModel.pairingState = .localNetworkClosed
        try await recordRender(
            JournalPairingWindow(model: pairingModel)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: pairingSheetSize,
            to: "xa-pairing-local-network-closed.png"
        )

        report.markScenario("pairing.openFailed.duplicate")
        pairingModel.pairingState = .openFailed(detail: DevicesCopy.pairingFailedTitle)
        try await recordRender(
            JournalPairingWindow(model: pairingModel)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: pairingSheetSize,
            to: "xa-pairing-open-failed-duplicate.png"
        )

        report.markScenario("pairing.openFailed.reason")
        pairingModel.pairingState = .openFailed(detail: "fx-reason-alpha")
        try await recordRender(
            JournalPairingWindow(model: pairingModel)
                .background(Color(nsColor: .windowBackgroundColor)),
            size: pairingSheetSize,
            to: "xa-pairing-open-failed-reason.png"
        )

        // 10. First-run ritual screens with pseudo-marked setup-copy.json.
        let thinkingCapable = JournalSetupState(
            schema: "solstone.setup-state.v1",
            journalPath: "/tmp/FxFolder",
            done: false,
            mark: .init(render: .uiTestSample, state: .locked, proposalID: "fx-prop-1"),
            thinking: .init(choice: nil, saved: false, capability: .ok, downloadBytes: 1_500_000_000),
            downloads: .init(
                speech: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil),
                thinking: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil)
            )
        )
        let thinkingDownloading = JournalSetupState(
            schema: "solstone.setup-state.v1",
            journalPath: "/tmp/FxFolder",
            done: false,
            mark: .init(render: .uiTestSample, state: .locked, proposalID: "fx-prop-1"),
            thinking: .init(choice: .local, saved: false, capability: .ok, downloadBytes: 1_500_000_000),
            downloads: .init(
                speech: .init(state: .downloading, attemptID: "fx-sp-1", bytesDone: 20_000_000, bytesTotal: 50_000_000),
                thinking: .init(state: .downloading, attemptID: "fx-att-1", bytesDone: 500_000_000, bytesTotal: 1_500_000_000)
            )
        )
        let thinkingCantRun = JournalSetupState(
            schema: "solstone.setup-state.v1",
            journalPath: "/tmp/FxFolder",
            done: false,
            mark: .init(render: .uiTestSample, state: .locked, proposalID: "fx-prop-1"),
            thinking: .init(choice: nil, saved: false, capability: .blocked, downloadBytes: nil),
            downloads: .init(
                speech: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil),
                thinking: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil)
            )
        )
        let thinkingFailed = JournalSetupState(
            schema: "solstone.setup-state.v1",
            journalPath: "/tmp/FxFolder",
            done: false,
            mark: .init(render: .uiTestSample, state: .locked, proposalID: "fx-prop-1"),
            thinking: .init(choice: .local, saved: false, capability: .ok, downloadBytes: 1_500_000_000),
            downloads: .init(
                speech: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil),
                thinking: .init(state: .error, attemptID: "fx-att-1", bytesDone: 500_000_000, bytesTotal: 1_500_000_000, error: .init(code: "err", detail: "fx-err-01"))
            )
        )

        let ritualCases: [(String, (JournalFirstRunModel) -> Void)] = [
            ("welcome", { $0.applySnapshotState(route: .ritual(.welcome), setupCopy: setupCopy, loginFailure: JournalFirstRunCopy.loginItemChangeFailed) }),
            ("folder", { $0.applySnapshotState(route: .ritual(.folder), setupCopy: setupCopy) }),
            ("mark-proposed", { $0.applySnapshotState(route: .ritual(.mark), setupState: markProposedState, setupCopy: setupCopy, ownerNameInput: "FxOwner") }),
            ("mark-locked-unreadable", {
                let s = JournalSetupState(
                    schema: "solstone.setup-state.v1",
                    journalPath: "/tmp/FxFolder",
                    done: false,
                    mark: .init(render: nil, state: .locked, proposalID: nil),
                    thinking: .init(choice: nil, saved: false, capability: .ok, downloadBytes: nil),
                    downloads: .init(speech: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil), thinking: .init(state: .idle, attemptID: nil, bytesDone: 0, bytesTotal: nil))
                )
                $0.applySnapshotState(route: .ritual(.mark), setupState: s, setupCopy: setupCopy)
            }),
            ("thinking-capable", { $0.applySnapshotState(route: .ritual(.thinking), setupState: thinkingCapable, setupCopy: setupCopy) }),
            ("thinking-cant-run", { $0.applySnapshotState(route: .ritual(.thinking), setupState: thinkingCantRun, setupCopy: setupCopy) }),
            ("thinking-downloading", { $0.applySnapshotState(route: .ritual(.thinking), setupState: thinkingDownloading, setupCopy: setupCopy, draftThinkingChoice: .local) }),
            ("thinking-failed", { $0.applySnapshotState(route: .ritual(.thinking), setupState: thinkingFailed, setupCopy: setupCopy, draftThinkingChoice: .local) }),
            ("setup-progress", {
                $0.applySnapshotState(route: .ritual(.setupProgress), setupState: thinkingDownloading, setupCopy: setupCopy)
                $0.currentStep = "fx-step-alpha"
                $0.setupRenderedLog = "fx-log-alpha"
            }),
            ("name-location", { $0.applySnapshotState(route: .ritual(.nameLocation)) }),
            ("finish-in-browser", { $0.applySnapshotState(route: .ritual(.finishInBrowser), errorMessage: LocalHTTPError.linkFailed.localizedDescription) }),
            ("adopting", {
                $0.route = .adopting
                $0.adoptMessage = JournalFirstRunCopy.adoptOpening
            }),
            ("handoff-error", {
                $0.applySnapshotState(route: .ritual(.welcome), setupCopy: setupCopy)
                $0.handoffError = JournalFirstRunCopy.handoffNotDelivered
            }),
        ]

        for (label, configure) in ritualCases {
            let fx = makeModel(startResults: [], probeResults: [])
            configure(fx.model)
            try await recordRender(
                JournalFirstRunView(model: fx.model, minSize: setupSize, background: background),
                size: setupSize,
                to: "xa-setup-\(label).png"
            )
        }

        // Dark-appearance spot check on home and thinking-capable.
        windowModel.selectedPane = .home
        try await recordRender(
            ZStack {
                background
                JournalSettingsWindow(model: windowModel, updateController: updateController, openURL: { _ in true })
            },
            size: windowSize,
            to: "xa-window-home-running-dark.png",
            appearance: .darkAqua
        )
        let darkThinking = makeModel(startResults: [], probeResults: [])
        darkThinking.model.applySnapshotState(route: .ritual(.thinking), setupState: thinkingCapable, setupCopy: setupCopy)
        try await recordRender(
            JournalFirstRunView(model: darkThinking.model, minSize: setupSize, background: background),
            size: setupSize,
            to: "xa-setup-thinking-capable-dark.png",
            appearance: .darkAqua
        )

        let data = try JSONEncoder().encode(report)
        try data.write(to: URL(fileURLWithPath: reportPath))
    }

    private func loadPseudoSetupCopy(env: [String: String]) throws -> JournalSetupCopy {
        if let customPath = env["SOLSTONE_PSEUDO_LOCALE_SETUP_COPY"] {
            return try JournalSetupCopy.decodeQualified(Data(contentsOf: URL(fileURLWithPath: customPath)))
        }
        return try loadSetupFixtureCopy()
    }

    private func makeRunningSupervisor(root: URL) async throws -> JournalSupervisor {
        let supervisor = JournalSupervisor(
            gate: MockSingleSupervisorGate(),
            materializer: MockRuntimeMaterializer(result: .success(try makePseudoRuntime())),
            runner: MockSupervisedChildRunner(),
            readinessGate: MockJournalReadinessGate(result: .ready)
        )
        _ = configureInMemoryReceiptContext(supervisor)
        _ = await supervisor.start(journalRoot: root)
        supervisor.applyRuntimeStatus(.running)
        return supervisor
    }

    private func makePseudoRuntime() throws -> MaterializedRuntime {
        try makeRuntime()
    }
}

private struct PseudoDevicesClient: JournalDevicesClientProtocol {
    let devices: [DeviceRow]
    func listDevices() async throws -> [DeviceRow] { devices }
    func localNetworkStatus() async throws -> LocalNetworkStatus { LocalNetworkStatus(open: true, listeningOn: "local_network") }
    func openLocalNetwork() async throws -> LocalNetworkStatus { LocalNetworkStatus(open: true, listeningOn: "local_network") }
    func startPairing() async throws -> PairStartResponse { throw JournalDevicesClientError.serverStatus(599) }
    func nonceStatus(nonce: String) async throws -> NonceStatusResponse { throw JournalDevicesClientError.serverStatus(599) }
    func unpairDevice(fingerprint: String) async throws -> UnpairResponse { throw JournalDevicesClientError.serverStatus(599) }
}

@MainActor
private final class PseudoLoginItemManager: LoginItemManaging {
    var status: SMAppService.Status = .notRegistered
    func register() throws {}
    func unregister() throws {}
    func unregisterAwaitingCompletion() async throws {}
}

@MainActor
private final class PseudoUpdater: SparkleUpdating {
    var automaticallyChecksForUpdates = false
    var automaticallyDownloadsUpdates = false
    var updateCheckInterval: TimeInterval = 86_400
    var sessionInProgress = false
    var userAgentString = "journal Sparkle"
    func checkForUpdates() {}
    func checkForUpdatesInBackground() {}
    func start() throws {}
}
