// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Foundation

public struct JournalSetupCopy: Decodable, Equatable, Sendable {
    public var heading: String
    public var footer: String
    public var welcome: Welcome
    public var fits: Fits
    public var login: Login
    public var folder: Folder
    public var mark: Mark
    public var name: Name?
    public var thinking: Thinking
    public var downloads: Downloads

    public struct Welcome: Decodable, Equatable, Sendable {
        public var title: String
        public var body: String
        public var howItFits: [String]

        private enum CodingKeys: String, CodingKey {
            case title, body
            case howItFits = "how_it_fits"
        }
    }

    public struct Fits: Decodable, Equatable, Sendable {
        public var title: String
        public var journalTerm: String
        public var journal: String
        public var appTerm: String
        public var app: String
        public var thinkingTerm: String
        public var thinking: String

        private enum CodingKeys: String, CodingKey {
            case title, journal, app, thinking
            case journalTerm = "journal_term"
            case appTerm = "app_term"
            case thinkingTerm = "thinking_term"
        }
    }

    public struct Login: Decodable, Equatable, Sendable {
        public var label: String
        public var help: String
    }

    public struct Folder: Decodable, Equatable, Sendable {
        public var title: String
        public var help: String
        public var change: String
        public var continueLabel: String

        private enum CodingKeys: String, CodingKey {
            case title, help, change
            case continueLabel = "continue"
        }
    }

    public struct Mark: Decodable, Equatable, Sendable {
        public var title: String
        public var help: String
        public var error: String
        public var permanence: String
        public var tryAnother: String
        public var continueLabel: String

        private enum CodingKeys: String, CodingKey {
            case title, help, error, permanence
            case tryAnother = "try_another"
            case continueLabel = "continue"
        }
    }

    public struct Name: Decodable, Equatable, Sendable {
        public var label: String
        public var placeholder: String
        public var help: String
        public var errorRequired: String
        public var errorPath: String
        public var errorInvalid: String
        public var errorPlaceholder: String

        private enum CodingKeys: String, CodingKey {
            case label, placeholder, help
            case errorRequired = "error_required"
            case errorPath = "error_path"
            case errorInvalid = "error_invalid"
            case errorPlaceholder = "error_placeholder"
        }

        public init(
            label: String,
            placeholder: String,
            help: String,
            errorRequired: String,
            errorPath: String,
            errorInvalid: String,
            errorPlaceholder: String
        ) {
            self.label = label
            self.placeholder = placeholder
            self.help = help
            self.errorRequired = errorRequired
            self.errorPath = errorPath
            self.errorInvalid = errorInvalid
            self.errorPlaceholder = errorPlaceholder
        }
    }

    public struct Choice: Decodable, Equatable, Sendable {
        public var id: String
        public var label: String
        public var sub: String
        public var description: String
    }

    public struct Thinking: Decodable, Equatable, Sendable {
        public var title: String
        public var choices: [Choice]
        public var defaultLine: String
        public var sizeUnknown: String
        public var later: String
        public var change: String
        public var continueLabel: String
        public var chooseLater: String
        public var spareComputerSummary: String?
        public var spareComputerBody: String?

        private enum CodingKeys: String, CodingKey {
            case title, choices
            case defaultLine = "default_line"
            case sizeUnknown = "size_unknown"
            case later, change
            case continueLabel = "continue"
            case chooseLater = "choose_later"
            case spareComputerSummary = "spare_computer_summary"
            case spareComputerBody = "spare_computer_body"
        }

        public init(
            title: String,
            choices: [Choice],
            defaultLine: String,
            sizeUnknown: String,
            later: String,
            change: String,
            continueLabel: String,
            chooseLater: String,
            spareComputerSummary: String? = nil,
            spareComputerBody: String? = nil
        ) {
            self.title = title
            self.choices = choices
            self.defaultLine = defaultLine
            self.sizeUnknown = sizeUnknown
            self.later = later
            self.change = change
            self.continueLabel = continueLabel
            self.chooseLater = chooseLater
            self.spareComputerSummary = spareComputerSummary
            self.spareComputerBody = spareComputerBody
        }
    }

    public struct Downloads: Decodable, Equatable, Sendable {
        public var speech: String
        public var thinking: String
        public var progress: String
        public var cancel: String
        public var retry: String
        public var error: String
        public var idle: String
        public var complete: String
        public var cancelled: String
    }

    public static func decodeQualified(_ data: Data) throws -> JournalSetupCopy {
        let decoded = try JSONDecoder().decode(Document.self, from: data)
        guard decoded.schema == "solstone.setup-copy.v1" else {
            throw JournalSetupCopyLoaderError.unqualified
        }
        let copy = decoded.copy
        guard copy.isQualified else {
            throw JournalSetupCopyLoaderError.unqualified
        }
        return copy
    }

    var isQualified: Bool {
        !heading.isEmpty
            && !footer.isEmpty
            && welcome.isQualified
            && fits.isQualified
            && login.isQualified
            && folder.isQualified
            && mark.isQualified
            && (name?.isQualified ?? true)
            && thinking.isQualified
            && downloads.isQualified
    }
}

extension JournalSetupCopy.Welcome {
    var isQualified: Bool {
        !title.isEmpty && !body.isEmpty && !howItFits.isEmpty && howItFits.allSatisfy { !$0.isEmpty }
    }
}

extension JournalSetupCopy.Fits {
    var isQualified: Bool {
        !title.isEmpty && !journalTerm.isEmpty && !journal.isEmpty
            && !appTerm.isEmpty && !app.isEmpty
            && !thinkingTerm.isEmpty && !thinking.isEmpty
    }
}

extension JournalSetupCopy.Login {
    var isQualified: Bool { !label.isEmpty && !help.isEmpty }
}

extension JournalSetupCopy.Folder {
    var isQualified: Bool {
        !title.isEmpty && !help.isEmpty && !change.isEmpty && !continueLabel.isEmpty
    }
}

extension JournalSetupCopy.Mark {
    var isQualified: Bool {
        !title.isEmpty && !help.isEmpty && !error.isEmpty && !permanence.isEmpty
            && !tryAnother.isEmpty && !continueLabel.isEmpty
    }
}

extension JournalSetupCopy.Name {
    var isQualified: Bool {
        !label.isEmpty && !placeholder.isEmpty && !help.isEmpty
            && !errorRequired.isEmpty && !errorPath.isEmpty
            && !errorInvalid.isEmpty && !errorPlaceholder.isEmpty
    }
}

extension JournalSetupCopy.Thinking {
    var isQualified: Bool {
        !choices.isEmpty
            && choices.allSatisfy(\.isQualified)
            && defaultLine.contains("{size}")
            && !sizeUnknown.isEmpty && !later.isEmpty && !change.isEmpty
            && !continueLabel.isEmpty && !chooseLater.isEmpty
    }
}

extension JournalSetupCopy.Choice {
    var isQualified: Bool {
        !id.isEmpty && !label.isEmpty && !sub.isEmpty && !description.isEmpty
    }
}

extension JournalSetupCopy.Downloads {
    var isQualified: Bool {
        !speech.isEmpty && !thinking.isEmpty && !progress.isEmpty && !cancel.isEmpty
            && !retry.isEmpty && !error.isEmpty && !idle.isEmpty && !complete.isEmpty
            && !cancelled.isEmpty
    }
}

public enum JournalSetupCopyLoaderError: Error, Equatable {
    case failed
    case unqualified
}

public struct JournalSetupCopyLoader: Sendable {
    public static let stdoutCap = 256 * 1024
    public static let timeout: Duration = .seconds(30)

    private let materializer: any RuntimeMaterializing
    private let subprocessRunner: any SubprocessRunning

    public init(
        materializer: any RuntimeMaterializing = NativeJournalRuntimeMaterializer(),
        subprocessRunner: any SubprocessRunning = SubprocessRunner()
    ) {
        self.materializer = materializer
        self.subprocessRunner = subprocessRunner
    }

    public func load() async throws -> JournalSetupCopy {
        let runtime: MaterializedRuntime
        do {
            runtime = try await materializer.materialize(excludingLiveKey: nil)
        } catch {
            throw JournalSetupCopyLoaderError.failed
        }

        var environment = runtime.environment
        environment["SOLSTONE_LOCALE"] = JournalCopy.language
        let inherited = environment["PATH"].flatMap { $0.isEmpty ? nil : $0 }
            ?? "/usr/bin:/bin:/usr/sbin:/sbin"
        environment["PATH"] = runtime.layout.binDir.path + ":" + inherited

        let output = CopyOutput()
        let result: SubprocessResult
        do {
            result = try await withTaskCancellationHandler {
                try Task.checkCancellation()
                return try await subprocessRunner.run(
                    executable: runtime.layout.solstoneBinary,
                    arguments: ["journal", "setup-copy", "--json"],
                    environment: environment,
                    timeout: Self.timeout,
                    stdoutHandler: { chunk in
                        output.append(chunk, cap: Self.stdoutCap, cancel: {
                            subprocessRunner.cancelAll()
                        })
                    },
                    stderrHandler: { _ in }
                )
            } onCancel: {
                subprocessRunner.cancelAll()
            }
        } catch is CancellationError {
            throw CancellationError()
        } catch {
            throw JournalSetupCopyLoaderError.failed
        }

        try Task.checkCancellation()
        guard !output.overrun, result.terminationReason == .exit, result.exitCode == 0 else {
            throw JournalSetupCopyLoaderError.failed
        }
        do {
            return try JournalSetupCopy.decodeQualified(output.data)
        } catch is CancellationError {
            throw CancellationError()
        } catch {
            throw JournalSetupCopyLoaderError.unqualified
        }
    }
}

private final class CopyOutput: @unchecked Sendable {
    private let lock = NSLock()
    private var storage = Data()
    private var didOverrun = false

    var data: Data {
        lock.lock()
        defer { lock.unlock() }
        return storage
    }

    var overrun: Bool {
        lock.lock()
        defer { lock.unlock() }
        return didOverrun
    }

    func append(_ chunk: Data, cap: Int, cancel: () -> Void) {
        let tooBig: Bool
        lock.lock()
        storage.append(chunk)
        tooBig = storage.count > cap
        if tooBig { didOverrun = true }
        lock.unlock()
        if tooBig { cancel() }
    }
}

private struct Document: Decodable {
    let schema: String
    let copy: JournalSetupCopy

    private enum CodingKeys: CodingKey { case schema }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        schema = try container.decode(String.self, forKey: .schema)
        copy = try JournalSetupCopy(from: decoder)
    }
}
