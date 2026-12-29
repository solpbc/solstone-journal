// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation
import JournalRuntimeTestSupport
import Testing
@testable import JournalRuntime

@Suite("JournalSetupCopyLoader")
struct JournalSetupCopyLoaderTests {
    @Test func fixtureDocumentHasRequiredKeys() throws {
        let object = try JSONSerialization.jsonObject(with: fixtureData()) as? [String: Any]
        let document = try #require(object)
        #expect(document["schema"] as? String == "solstone.setup-copy.v1")
        #expect(document["heading"] is String)
        #expect(document["footer"] is String)
        let welcome = try #require(document["welcome"] as? [String: Any])
        #expect(welcome["title"] is String)
        #expect(welcome["body"] is String)
        let howItFits = try #require(welcome["how_it_fits"] as? [Any])
        #expect(!howItFits.isEmpty)
        #expect(howItFits.allSatisfy { $0 is String })

        let fits = try #require(document["fits"] as? [String: Any])
        for key in ["title", "journal_term", "journal", "app_term", "app", "thinking_term", "thinking"] {
            #expect(fits[key] is String)
        }
        let login = try #require(document["login"] as? [String: Any])
        #expect(login["label"] is String)
        #expect(login["help"] is String)
        let folder = try #require(document["folder"] as? [String: Any])
        for key in ["title", "help", "change", "continue"] {
            #expect(folder[key] is String)
        }
        let mark = try #require(document["mark"] as? [String: Any])
        for key in ["title", "help", "error", "permanence", "try_another", "continue"] {
            #expect(mark[key] is String)
        }
        let name = try #require(document["name"] as? [String: Any])
        for key in ["label", "placeholder", "help", "error_required", "error_path", "error_invalid", "error_placeholder"] {
            #expect(name[key] is String)
        }
        let thinking = try #require(document["thinking"] as? [String: Any])
        #expect((thinking["default_line"] as? String)?.contains("{size}") == true)
        for key in ["size_unknown", "later", "change", "continue", "choose_later"] {
            #expect(thinking[key] is String)
        }
        let choices = try #require(thinking["choices"] as? [[String: Any]])
        #expect(choices.compactMap { $0["id"] as? String } == ["local", "spp", "byo"])
        let downloads = try #require(document["downloads"] as? [String: Any])
        for key in ["speech", "thinking", "progress", "cancel", "retry", "error", "idle", "complete", "cancelled"] {
            #expect(downloads[key] is String)
        }
    }

    @Test func successRecordsSetupCopyInvocation() async throws {
        let runtime = try makeRuntime()
        defer { try? FileManager.default.removeItem(at: runtime.layout.rootURL) }
        let subprocess = FakeSubprocessRunner()
        subprocess.enqueue("setup-copy", .success(stdout: try fixtureData()))
        let loader = JournalSetupCopyLoader(
            materializer: MockRuntimeMaterializer(result: .success(runtime)),
            subprocessRunner: subprocess
        )

        let copy = try await loader.load()

        let invocation = try #require(subprocess.invocations.first { $0.arguments.first == "journal" })
        #expect(invocation.arguments == ["journal", "setup-copy", "--json"])
        #expect(!invocation.arguments.contains("--journal"))
        #expect(invocation.timeout == JournalSetupCopyLoader.timeout)
        #expect(invocation.environment?["SOLSTONE_LOCALE"] == JournalCopy.language)
        let path = try #require(invocation.environment?["PATH"])
        #expect(path.split(separator: ":", maxSplits: 1).first.map(String.init) == runtime.layout.binDir.path)
        #expect(copy.thinking.choices.map(\.id) == ["local", "spp", "byo"])
        #expect(copy.thinking.defaultLine.contains("{size}"))
    }

    @Test func nonZeroExitFails() async throws {
        let loader = try makeLoader(response: .success(exitCode: 1))
        await #expect(throws: JournalSetupCopyLoaderError.failed) {
            try await loader.load()
        }
    }

    @Test func crashFails() async throws {
        let loader = try makeLoader(response: .failure("setup-copy crashed"))
        await #expect(throws: JournalSetupCopyLoaderError.failed) {
            try await loader.load()
        }
    }

    @Test func overrunCancelsAndFails() async throws {
        let subprocess = FakeSubprocessRunner()
        let runtime = try makeRuntime()
        defer { try? FileManager.default.removeItem(at: runtime.layout.rootURL) }
        let oversized = Data(repeating: 0x61, count: JournalSetupCopyLoader.stdoutCap + 1)
        subprocess.enqueue("setup-copy", .success(stdout: oversized))
        let loader = JournalSetupCopyLoader(
            materializer: MockRuntimeMaterializer(result: .success(runtime)),
            subprocessRunner: subprocess
        )

        await #expect(throws: JournalSetupCopyLoaderError.failed) {
            try await loader.load()
        }
        #expect(subprocess.cancelCount >= 1)
    }

    @Test func missingFieldIsUnqualified() async throws {
        var object = try #require(JSONSerialization.jsonObject(with: fixtureData()) as? [String: Any])
        var thinking = try #require(object["thinking"] as? [String: Any])
        thinking.removeValue(forKey: "choose_later")
        object["thinking"] = thinking
        let data = try JSONSerialization.data(withJSONObject: object)
        let loader = try makeLoader(response: .success(stdout: data))

        await #expect(throws: JournalSetupCopyLoaderError.unqualified) {
            try await loader.load()
        }
    }

    @Test func optionalGroupsAndNotesDecodeIndependently() throws {
        let original = try JournalSetupCopy.decodeQualified(fixtureData())
        var expected = original
        expected.name = nil
        expected.thinking.spareComputerSummary = nil
        expected.thinking.spareComputerBody = nil
        for absent: Any? in [nil, NSNull()] {
            let copy = try decodeFixture { document, thinking in
                document["name"] = absent
                thinking["spare_computer_summary"] = absent
                thinking["spare_computer_body"] = absent
            }
            #expect(copy == expected)
        }

        let summary = try decodeFixture { _, thinking in
            thinking["spare_computer_summary"] = "summary"
            thinking["spare_computer_body"] = nil
        }
        #expect(summary.thinking.spareComputerSummary == "summary")
        #expect(summary.thinking.spareComputerBody == nil)

        let body = try decodeFixture { _, thinking in
            thinking["spare_computer_summary"] = NSNull()
            thinking["spare_computer_body"] = ""
        }
        #expect(body.thinking.spareComputerSummary == nil)
        #expect(body.thinking.spareComputerBody == "")
    }

    @Test func usesExactKeysAndIgnoresAdditionalFields() throws {
        var expected = try JournalSetupCopy.decodeQualified(fixtureData())
        expected.thinking.title = ""
        expected.thinking.continueLabel = "next"
        expected.thinking.chooseLater = "later"
        let copy = try decodeFixture { document, thinking in
            document["extra"] = ["ignored": true]
            thinking["title"] = ""
            thinking["continue"] = "next"
            thinking["choose_later"] = "later"
            thinking["continueLabel"] = false
            thinking["chooseLater"] = false
        }
        #expect(copy == expected)
    }

    @Test func invalidSetupCopyCannotQualify() throws {
        #expect(throws: DecodingError.self) {
            try JournalSetupCopy.decodeQualified(Data("{".utf8))
        }
        #expect(throws: JournalSetupCopyLoaderError.unqualified) {
            try decodeFixture { document, _ in document["schema"] = "other" }
        }
        #expect(throws: JournalSetupCopyLoaderError.unqualified) {
            try decodeFixture { _, thinking in thinking["default_line"] = "no placeholder" }
        }
        #expect(throws: DecodingError.self) {
            try decodeFixture { document, _ in document["heading"] = nil }
        }
        #expect(throws: DecodingError.self) {
            try decodeFixture { document, _ in document["name"] = false }
        }
        #expect(throws: DecodingError.self) {
            try decodeFixture { _, thinking in thinking["spare_computer_body"] = 1 }
        }
        for (key, alias) in [("continue", "continueLabel"), ("choose_later", "chooseLater")] {
            #expect(throws: DecodingError.self) {
                try decodeFixture { _, thinking in
                    thinking[alias] = thinking.removeValue(forKey: key)
                }
            }
        }
    }

    @Test func currentFixtureDecodesNameGroup() throws {
        let copy = try JournalSetupCopy.decodeQualified(try fixtureData())
        let name = try #require(copy.name)
        #expect(!name.label.isEmpty)
        #expect(!name.errorRequired.isEmpty)
        #expect(!name.errorPlaceholder.isEmpty)
    }

    @Test func cancelCallsCancelAllAndFails() async throws {
        let subprocess = FakeSubprocessRunner()
        let runtime = try makeRuntime()
        defer { try? FileManager.default.removeItem(at: runtime.layout.rootURL) }
        subprocess.enqueue("setup-copy", .success(stdout: try fixtureData(), delay: .seconds(30)))
        let loader = JournalSetupCopyLoader(
            materializer: MockRuntimeMaterializer(result: .success(runtime)),
            subprocessRunner: subprocess
        )
        let task = Task {
            try await loader.load()
        }
        task.cancel()

        await #expect(throws: CancellationError.self) {
            try await task.value
        }
        #expect(subprocess.cancelCount >= 1)
    }

    private func makeLoader(response: FakeSubprocessRunner.Response) throws -> JournalSetupCopyLoader {
        let runtime = try makeRuntime()
        let subprocess = FakeSubprocessRunner()
        subprocess.enqueue("setup-copy", response)
        return JournalSetupCopyLoader(
            materializer: MockRuntimeMaterializer(result: .success(runtime)),
            subprocessRunner: subprocess
        )
    }

    private func decodeFixture(
        changing edit: (inout [String: Any], inout [String: Any]) -> Void
    ) throws -> JournalSetupCopy {
        var document = try #require(JSONSerialization.jsonObject(with: fixtureData()) as? [String: Any])
        var thinking = try #require(document["thinking"] as? [String: Any])
        edit(&document, &thinking)
        document["thinking"] = thinking
        return try JournalSetupCopy.decodeQualified(JSONSerialization.data(withJSONObject: document))
    }

    private func fixtureData() throws -> Data {
        let url = URL(filePath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/setup-copy.json")
        return try Data(contentsOf: url)
    }
}
