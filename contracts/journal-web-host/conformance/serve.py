#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Serve the import host fixtures on loopback and optionally open the Linux viewer."""
import argparse
import contextlib
import functools
import http.server
import json
from pathlib import Path
import subprocess
import threading
from urllib.parse import urlsplit


class Fixtures(http.server.SimpleHTTPRequestHandler):
    bootstrap_page = "index.html"
    # What the journal says of its own document, or None for an older journal.
    document_header = None
    acknowledged = 0
    requested = []

    def do_POST(self):
        if urlsplit(self.path).path != "/acknowledged":
            self.send_error(404)
            return
        Fixtures.acknowledged += 1
        self.send_response(204)
        self.end_headers()

    def do_GET(self):
        path = urlsplit(self.path).path
        if path == "/counts":
            body = json.dumps({"acknowledged": Fixtures.acknowledged, "requested": Fixtures.requested}).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        Fixtures.requested.append(path)
        if path.startswith("/app/"):
            body = (Path(self.directory) / "conformance/continuity.html").read_bytes()
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-cache")
            if Fixtures.document_header is not None:
                self.send_header(*Fixtures.document_header)
            self.end_headers()
            self.wfile.write(body)
            return
        if urlsplit(self.path).path == "/_bridge/bootstrap":
            self.send_response(303)
            self.send_header("Location", f"/conformance/{self.bootstrap_page}")
            self.end_headers()
            return
        super().do_GET()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--viewer", type=Path, help="installed Linux journal viewer launcher")
    parser.add_argument(
        "--page",
        default="index.html",
        choices=["index.html", "auth.html", "continuity.html"],
        help="conformance page to open on bootstrap",
    )
    parser.add_argument(
        "--older-journal",
        action="store_true",
        help="serve /app/ documents without the continuity header, as a journal rolled back would",
    )
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    contract = json.loads((root / "continuity.json").read_text())
    if not args.older_journal:
        Fixtures.document_header = (contract["shellHeader"], contract["shellHeaderValue"])
    Fixtures.bootstrap_page = args.page
    handler = functools.partial(Fixtures, directory=str(root))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        origin = f"http://127.0.0.1:{server.server_port}"
        print(f"{origin}/conformance/{args.page}", flush=True)
        if args.viewer is None:
            server.serve_forever()
            return
        with contextlib.ExitStack() as cleanup:
            threading.Thread(target=server.serve_forever, daemon=True).start()
            cleanup.callback(server.shutdown)
            viewer = cleanup.enter_context(subprocess.Popen([str(args.viewer.resolve())], stdin=subprocess.PIPE,
                                                           stdout=subprocess.PIPE))
            cleanup.callback(viewer.terminate)
            viewer.stdin.write(f"{origin}/_bridge/bootstrap?token=fixture\n".encode())
            viewer.stdin.flush()
            if viewer.stdout.read(1) != b"+":
                raise SystemExit("Viewer did not open the test journal.")
            raise SystemExit(viewer.wait())


if __name__ == "__main__":
    main()
