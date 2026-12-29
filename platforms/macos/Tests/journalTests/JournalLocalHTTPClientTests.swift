// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import Darwin
import Foundation
import Testing
@testable import journal

/// A real socket that answers once per connection and closes, the way the journal does on `Connection: close`.
private final class ClosingSocketServer: @unchecked Sendable {
    let path: String
    private let fd: Int32

    init(reply: String?) throws {
        path = "/tmp/jla-\(UUID().uuidString.prefix(8)).sock"
        fd = Darwin.socket(AF_UNIX, SOCK_STREAM, 0)
        var address = sockaddr_un()
        address.sun_family = sa_family_t(AF_UNIX)
        _ = withUnsafeMutablePointer(to: &address.sun_path) {
            $0.withMemoryRebound(to: CChar.self, capacity: 104) { strncpy($0, path, 103) }
        }
        let bound = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size)) }
        }
        try #require(bound == 0 && listen(fd, 64) == 0)
        let listener = fd
        Thread.detachNewThread {
            while true {
                let peer = accept(listener, nil, nil)
                guard peer >= 0 else { return }
                var noSigpipe: Int32 = 1
                setsockopt(peer, SOL_SOCKET, SO_NOSIGPIPE, &noSigpipe, socklen_t(MemoryLayout<Int32>.size))
                var buffer = [UInt8](repeating: 0, count: 1024)
                _ = read(peer, &buffer, buffer.count)
                if let reply { _ = reply.withCString { write(peer, $0, strlen($0)) } }
                close(peer)
            }
        }
    }

    deinit {
        shutdown(fd, SHUT_RDWR)
        close(fd)
        unlink(path)
    }
}

struct UnixHTTPExchangeTests {
    private let answer = "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello"
    private var request: URLRequest { URLRequest(url: URL(string: "http://localhost/init")!, timeoutInterval: 5) }

    private func exchange(_ server: ClosingSocketServer) async throws -> (Data, URLResponse) {
        try await JournalLocalHTTPClient.socketExchange(request, socket: server.path)
    }

    @Test func anAnswerFollowedByACloseIsAlwaysRead() async throws {
        let server = try ClosingSocketServer(reply: answer)
        for _ in 0..<300 {
            let result = try await exchange(server)
            #expect(result.0 == Data("hello".utf8))
        }
    }

    @Test func aCloseWithNoAnswerIsUnavailableAndDoesNotWaitForTheDeadline() async throws {
        let server = try ClosingSocketServer(reply: nil)
        let started = Date()
        do {
            _ = try await exchange(server)
            Issue.record("expected the exchange to fail")
        } catch let error as LocalHTTPError {
            guard case .unavailable = error else { Issue.record("got \(error)"); return }
        }
        #expect(Date().timeIntervalSince(started) < 4)
    }

    @Test func aPartialAnswerBeforeACloseIsInvalid() async throws {
        let server = try ClosingSocketServer(reply: "HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhe")
        do {
            _ = try await exchange(server)
            Issue.record("expected the exchange to fail")
        } catch let error as LocalHTTPError {
            guard case .invalidResponse = error else { Issue.record("got \(error)"); return }
        }
    }
}

struct JournalLocalHTTPClientTests {
    @Test func aLinkIsTheSameFolderAsItsTargetHoweverItIsWritten() throws {
        let base = FileManager.default.temporaryDirectory
            .appendingPathComponent("journal-same-root-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: base) }
        let target = base.appendingPathComponent("target", isDirectory: true)
        let other = base.appendingPathComponent("other", isDirectory: true)
        let link = base.appendingPathComponent("link", isDirectory: true)
        try FileManager.default.createDirectory(at: target, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: other, withIntermediateDirectories: true)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: target)

        for (left, right) in [(link, target), (target, link), (target, target)] {
            for slashes in [("", ""), ("/", ""), ("", "/")] {
                #expect(JournalLocalHTTPClient.sameRoot(left.path + slashes.0, right.path + slashes.1))
            }
        }
        #expect(!JournalLocalHTTPClient.sameRoot(link.path, other.path))
        try FileManager.default.removeItem(at: link)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: other)
        #expect(!JournalLocalHTTPClient.sameRoot(link.path, target.path))
    }

    @Test func aLinkIsOpenedOnlyWhenItIsAOneTimeLinkToTheCheckedPort() {
        let link = Data(#"{"url":"http://localhost:15415/?auth=abc","expires_in":60}"#.utf8)
        #expect(JournalLocalHTTPClient.linkAnswer(status: 200, body: link, port: 15415)
            == .link(URL(string: "http://localhost:15415/?auth=abc")!))
        for url in ["http://localhost:15416/?auth=abc", "https://localhost:15415/?auth=abc", "http://example.com:15415/?auth=abc",
                    "http://localhost:15415/app?auth=abc", "http://localhost:15415/?auth=", "http://localhost:15415/?auth=a&next=b",
                    "http://localhost:15415/?auth=abc#x", "http://localhost:15415/"] {
            let body = try! JSONSerialization.data(withJSONObject: ["url": url])
            #expect(JournalLocalHTTPClient.linkAnswer(status: 200, body: body, port: 15415) == .failed("the answer held no usable link"))
        }
        #expect(JournalLocalHTTPClient.linkAnswer(status: 200, body: Data("not json".utf8), port: 15415)
            == .failed("the answer held no usable link"))
    }

    @Test func onlyA404MeansAJournalWithoutLinks() {
        #expect(JournalLocalHTTPClient.linkAnswer(status: 404, body: Data(), port: 5015) == .noLinks)
        let busy = Data(#"{"error":"too many unused links; try again in a minute"}"#.utf8)
        #expect(JournalLocalHTTPClient.linkAnswer(status: 400, body: busy, port: 5015)
            == .failed("status 400: too many unused links; try again in a minute"))
        for status in [0, 401, 409, 500, 503] {
            guard case .failed = JournalLocalHTTPClient.linkAnswer(status: status, body: Data(), port: 5015) else {
                Issue.record("status \(status) must fail"); continue
            }
        }
    }
}
