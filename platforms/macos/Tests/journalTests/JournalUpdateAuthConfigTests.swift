// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation
import os
import Sparkle
import Testing
@testable import UpdateKit

@Suite("Journal.app post-quantum update configuration")
@MainActor
struct JournalUpdateAuthConfigTests {
    @Test func infoPlistEnablesVerifyUpdateBeforeExtraction() throws {
        let plistURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Sources/journal/Info.plist")
        let data = try Data(contentsOf: plistURL)
        let plist = try #require(try PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any])
        #expect((plist["SUVerifyUpdateBeforeExtraction"] as? Bool) == true)
        #expect((plist["CFBundleIdentifier"] as? String) == "app.solstone.journal")
        #expect(SPUUpdateAuth.product(forBundleIdentifier: "app.solstone.journal") == "solstone-journal-macos")
        #expect(SPUUpdateAuth.activeRootKeyIDHex() == "fb5e780adab5e79a9afabc56b3cb83410f97ae0f4adf431170b382e935cc22bd")
        #expect(!SPUUpdateAuth.allowsLoopbackHTTP())
    }

    @Test func installFailureRecoveryRunsAfterStage2Refusal() async throws {
        var recovered = false
        let suiteName = "journal-pq-recovery-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suiteName))
        defer { defaults.removePersistentDomain(forName: suiteName) }

        let controller = UpdateController(
            feedURL: "https://updates.solstone.app/journal-macos/appcast.xml",
            publicKey: "5EP/CLtfMrN2qC8zWsHeIWcPVPjqFH7hW4m8cGX7Qg0=",
            runningVersion: { "2.0.102" },
            log: Logger(subsystem: "test.journal.pq", category: "recovery"),
            errorDomain: "app.solstone.journal.updates",
            installFailureRecovery: { recovered = true },
            defaults: defaults
        ) { _, _ in NilSpyUpdater() }

        controller.readyToInstall { _ in }
        controller.installWaitingUpdate()
        try await Task.sleep(for: .milliseconds(50))
        let refusal = NSError(
            domain: SUSparkleErrorDomain,
            code: Int(SUError.updateAuthError.rawValue),
            userInfo: [NSLocalizedDescriptionKey: "staged offer revoked"]
        )
        controller.presentUpdaterError(refusal)
        try await Task.sleep(for: .milliseconds(50))
        #expect(recovered)
    }
}

@MainActor
private final class NilSpyUpdater: SparkleUpdating {
    var automaticallyChecksForUpdates = true
    var updateCheckInterval: TimeInterval = 86_400
    var automaticallyDownloadsUpdates = false
    var sessionInProgress = false
    var userAgentString = "solstone"
    func checkForUpdates() {}
    func checkForUpdatesInBackground() {}
    func start() throws {}
}
