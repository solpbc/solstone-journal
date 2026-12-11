# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Run against a patched binary, with an intentionally unreliable local PLC."""
import base64
import http.server
import json
import os
import secrets
import socket
import subprocess
import sys
import tempfile
import threading
import urllib.error
import urllib.request

from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat


def recovery(malformed=False):
    key = ec.generate_private_key(ec.SECP256R1()).public_key()
    value = int.from_bytes(bytes([128, 36]) + key.public_bytes(
        Encoding.X962, PublicFormat.CompressedPoint), "big")
    if malformed:
        value = int.from_bytes(bytes([128, 36, 2]) + bytes([255])*32, "big")
    result = ""
    while value:
        value, n = divmod(value, 58)
        result = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"[n] + result
    return "did:key:z" + result


class Directory(http.server.BaseHTTPRequestHandler):
    writes = []
    mode = "active"

    def log_message(self, *_args):
        pass

    def do_POST(self):
        data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        self.writes.append((self.path[1:], data))
        # Simulate a successful write whose response was lost.
        self.close_connection = True

    def do_GET(self):
        if len(self.writes) < 2 or not self.path.endswith("/log/audit"):
            self.send_error(503)
            return
        did, op = self.writes[0]
        op = json.loads(json.dumps(op))
        if self.mode=="moved":
            op["services"]["atproto_pds"]["endpoint"]="https://other.example.org"
        if self.mode=="rotated":
            op["verificationMethods"]["atproto"]=recovery()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps([dict(did=did, operation=op, cid="synthetic",
                                     createdAt="2026-12-11T00:00:00Z")]).encode())


def test(binary):
    host = "aaaaaaaa.solstone.me"
    with tempfile.TemporaryDirectory() as data, http.server.HTTPServer(("127.0.0.1", 0), Directory) as plc:
        threading.Thread(target=plc.serve_forever, daemon=True).start()
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        admin = secrets.token_hex(32)
        env = dict(PATH=os.environ["PATH"], RUST_LOG="info", PDS_PRODUCTION="true",
                   PDS_HOSTNAME=host, PDS_OWNER_ORIGIN=host, PDS_ACCEPTING_MIGRATIONS="true", PDS_SERVICE_DID="did:web:" + host,
                   PDS_PASSKEY_RP_ID=host, PDS_SERVICE_HANDLE_DOMAINS=host, PDS_DURABILITY_PROFILE="sql",
                   PDS_DATA_DIRECTORY=data, PDS_ADMIN_PASSWORD=admin, PDS_JWT_SECRET=secrets.token_hex(32),
                   PDS_PORT=str(port), PDS_BIND="127.0.0.1", PDS_INVITE_REQUIRED="true",
                   PDS_DID_PLC_URL="http://127.0.0.1:%d" % plc.server_port)
        def start():
            p = subprocess.Popen([binary], env=env, cwd=data, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            lines = []
            for line in p.stdout:
                if "HTTP listening" in line:
                    threading.Thread(target=lambda: list(p.stdout), daemon=True).start()
                    return p
                lines.append(line)
            raise RuntimeError("".join(lines[-4:]))

        def rpc(name, body, auth=None):
            headers = {"Content-Type":"application/json"}
            if auth:
                headers["Authorization"] = auth
            url = f"http://127.0.0.1:{port}/xrpc/" + (name if name.startswith("com.") else "com.atproto.server." + name)
            req = urllib.request.Request(url, headers=headers, data=None if body is None else json.dumps(body).encode())
            try:
                with urllib.request.urlopen(req, timeout=15) as response:
                    return json.load(response)
            except urllib.error.HTTPError as exc:
                return json.load(exc)

        def stop(server):
            server.terminate()
            server.wait(timeout=15)

        server = start()
        try:
            code = rpc("createInviteCode", {"useCount":1}, "Basic " + base64.b64encode(("admin:"+admin).encode()).decode())
            assert "code" in code, code
            info = dict(handle=host, email="test@example.org", inviteCode=code["code"], password=secrets.token_urlsafe(30))
            assert rpc("createAccount",dict(info,did="did:web:example.org")).get("error")=="InvalidDid"
            assert "error" in rpc("createAccount", info) and not Directory.writes
            assert "error" in rpc("createAccount",dict(info,recoveryKey=recovery(True))) and not Directory.writes
            info["recoveryKey"] = recovery()
            result = rpc("createAccount", info)
            assert "error" in result and len(Directory.writes) == 1, result.get("error")
            stop(server)
            server = start()
            migration = dict(info, did="did:plc:bbbbbbbbbbbbbbbbbbbbbbbb")
            migration.pop("recoveryKey")
            assert rpc("createAccount",migration).get("error")=="AccountAlreadyExists"
            assert "error" in rpc("createAccount", dict(info, recoveryKey=recovery())) and len(Directory.writes)==1
            result = rpc("createAccount", info)
            assert result.get("did") == Directory.writes[0][0], result.get("message")
            assert len(Directory.writes)==2 and Directory.writes[0]==Directory.writes[1]
            assert Directory.writes[0][1]["rotationKeys"][0]==info["recoveryKey"]
            assert "error" in rpc("createAccount",info) and len(Directory.writes)==2
            bearer = "Bearer " + result["accessJwt"]
            assert rpc("getSession",None,bearer)["handle"] == host
            aud = "did:web:services.solstone.app:pds:12345678-1234-1234-1234-123456789abc"
            proof = rpc("getServiceAuth?aud=" + aud + "&lxm=app.solstone.pds.claim",None,bearer)
            assert "token" in proof, proof.get("message")
            claims = json.loads(base64.urlsafe_b64decode(proof["token"].split(".")[1]+"=="))
            assert claims["iss"]==result["did"] and claims["aud"]==aud and claims["lxm"]=="app.solstone.pds.claim"
            assert claims["exp"]-claims["iat"]<=120
            record={"$type":"app.bsky.feed.post","text":"synthetic","createdAt":"2026-12-11T00:00:00.000Z"}
            space={"spaceType":"app.bsky.group","skey":"first","policy":{"$type":"com.atproto.memberspace.policy"}}
            created=rpc("com.atproto.space.createSpace",space,bearer)
            assert "space" in created,created
            for Directory.mode in ["moved","rotated"]:
                refused=rpc("com.atproto.space.createSpace",dict(space,skey=Directory.mode),bearer)
                assert refused.get("error")=="InvalidDidDoc",refused
                refused=rpc("com.atproto.repo.createRecord",dict(repo=result["did"],collection="app.bsky.feed.post",record=record),bearer)
                assert refused.get("error")=="InvalidDidDoc", refused.get("error")
            stop(server)
            for Directory.mode in ["moved","rotated"]:
                try:
                    server=start()
                except RuntimeError as exc:
                    assert "repository moved or signing authority changed" in str(exc), str(exc)
                else:
                    raise AssertionError("stale writer started")
            Directory.mode="active"
            server=start()
            write=rpc("com.atproto.repo.createRecord",dict(repo=result["did"],collection="app.bsky.feed.post",record=record),bearer)
            assert "uri" in write,write.get("message")
            print("stale and moved restores fenced, valid restart accepted a write")
            print("one DID after lost response, offline audit and restart; session and claim proof passed")
        finally:
            stop(server)
            plc.shutdown()


if __name__ == "__main__":
    test(os.path.abspath(sys.argv[1]))
