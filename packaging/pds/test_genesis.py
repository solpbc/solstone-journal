# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Run against a patched binary, with an intentionally unreliable local PLC."""
import base64
import http.server
import http.client
import hashlib
import hmac
import time
import sqlite3
import json
import os
import secrets
import socket
import ssl
import datetime
from pathlib import Path
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.kdf.hkdf import HKDF
import subprocess
import sys
import tempfile
import threading
import urllib.error
import urllib.request

from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat


def certificate():
    key = ec.generate_private_key(ec.SECP256R1())
    name = x509.Name([x509.NameAttribute(x509.NameOID.COMMON_NAME, "localhost")])
    now = datetime.datetime.now(datetime.timezone.utc)
    cert = (x509.CertificateBuilder().subject_name(name).issuer_name(name)
            .public_key(key.public_key()).serial_number(x509.random_serial_number())
            .not_valid_before(now - datetime.timedelta(minutes=1))
            .not_valid_after(now + datetime.timedelta(hours=1))
            .add_extension(x509.SubjectAlternativeName([x509.DNSName("localhost")]), False)
            .sign(key, hashes.SHA256()))
    return cert, key


def recovery(malformed=False, secret=None):
    key = ec.generate_private_key(ec.SECP256R1()).public_key()
    if secret:
        scalar = HKDF(algorithm=hashes.SHA256(), length=32, salt=bytes([0]),
                      info=b"solstone/journal/plc-recovery/p256/v1").derive(secret)
        key = ec.derive_private_key(int.from_bytes(scalar, "big"), ec.SECP256R1()).public_key()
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
        (Path(data)/"config").mkdir()
        (Path(data)/"config/journal.json").write_text("{}")
        root = Path(data)/"pds/live"
        root.mkdir(parents=True)
        store = root / "store"
        store.mkdir()
        (store/"data").mkdir()
        (store/".writer").touch()
        (root/"control.json").write_text("{}")
        certificate_server, private = certificate()
        client, client_private = certificate()
        (root/"client.pem").write_bytes(client.public_bytes(Encoding.PEM))
        (root/"client.key").write_bytes(client_private.private_bytes(Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))
        ctx = ssl.create_default_context(cadata=certificate_server.public_bytes(Encoding.PEM).decode())
        ctx.load_cert_chain(root/"client.pem", root/"client.key")
        def encoded(raw):
            return base64.b64encode(raw).decode()
        config = dict(admin=admin, jwt=secrets.token_hex(32), handoff=secrets.token_hex(32),
                      client=encoded(client.public_bytes(Encoding.DER)),
                      server=encoded(certificate_server.public_bytes(Encoding.DER)),
                      server_key=encoded(private.private_bytes(Encoding.DER, serialization.PrivateFormat.PKCS8, serialization.NoEncryption())))
        env = dict(RUST_LOG="info", PDS_PRODUCTION="true",
                   PDS_HOSTNAME=host, PDS_OWNER_ORIGIN=host, PDS_ACCEPTING_MIGRATIONS="true", PDS_SERVICE_DID="did:web:" + host,
                   PDS_PASSKEY_RP_ID=host, PDS_SERVICE_HANDLE_DOMAINS=host, PDS_DURABILITY_PROFILE="sql",
                   PDS_DATA_DIRECTORY="data",
                   PDS_PORT=str(port), PDS_BIND="127.0.0.1", PDS_INVITE_REQUIRED="true",
                   PDS_DID_PLC_URL="http://127.0.0.1:%d" % plc.server_port)
        def start():
            if os.name=="nt":
                env["SystemRoot"]=os.environ["SystemRoot"]
            p = subprocess.Popen([binary], env=env, cwd=store, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            p.stdin.write(json.dumps(config)+"\n")
            p.stdin.flush()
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
            url = f"https://localhost:{port}/xrpc/" + (name if name.startswith("com.") else "com.atproto.server." + name)
            req = urllib.request.Request(url, headers=headers, data=None if body is None else json.dumps(body).encode())
            try:
                with urllib.request.urlopen(req, timeout=15, context=ctx) as response:
                    return json.load(response)
            except urllib.error.HTTPError as exc:
                return json.load(exc)

        def stop(server):
            server.stdin.close()
            server.wait(timeout=15)

        if os.name == "nt":
            # Keep the first store's ACL when moving it. Expose a file from
            # that store as the startup probe at the original location.
            first = start()
            first.kill()
            first.wait(timeout=10)
            old = root / "moved"
            store.rename(old)
            store.mkdir()
            (store / "data").mkdir()
            (store / ".writer").touch()
            probe = root / "control.json"
            probe.unlink()
            os.link(old / ".writer", probe)
            # Launching again on the same port also checks that termination
            # of the bootstrap took its detached worker with it.
        server = start()
        try:
            def portal(path, ticket=None, cookie=None):
                conn = http.client.HTTPSConnection("localhost", port, context=ctx, timeout=10)
                try:
                    headers = {"Host": host, "Content-Type":"application/x-www-form-urlencoded"}
                    if cookie:
                        headers["Cookie"] = cookie
                        headers["Origin"] = "https://" + host
                        headers["Sec-Fetch-Site"] = "same-origin"
                    field = "ticket" if path.startswith("/.well-known/") else "token"
                    conn.request("POST" if ticket else "GET", path, field+"="+ticket if ticket else None, headers)
                    response = conn.getresponse()
                    if response.status == 200:
                        assert response.getheader("Referrer-Policy") == "same-origin"
                    return response.status, response.getheader("Set-Cookie","").split(";")[0]
                finally:
                    conn.close()
            assert portal("/account/migrate")[0] == 403
            assert portal("/account/migrate/out")[0] == 403
            body = str(int(time.time()*1000))+".in"
            ticket = body+"."+hmac.new(config["handoff"].encode(),body.encode(),hashlib.sha256).hexdigest()
            route = "/.well-known/solstone-move"
            assert portal(route)[0] == 200
            assert portal(route, ticket+"0")[0] == 403
            status, session = portal(route, ticket)
            assert status == 303 and session.startswith("__Host-journal-move="), status
            assert portal(route, ticket)[0] == 403
            assert portal("/account/migrate", cookie=session)[0] in (200,303)
            # An incomplete import must still be cancellable. Once an
            # unresolved submission is stored, neither cancel nor abandon
            # may erase it, even through the same authorized session.
            browser = secrets.token_hex(32)
            row = hashlib.sha256(browser.encode()).hexdigest()
            cookies = session + "; atproto_pds_migration=" + browser
            now = datetime.datetime.now(datetime.timezone.utc)
            with sqlite3.connect(store / "data/accounts.sqlite") as fixture:
                fixture.execute("""INSERT INTO migration
                    (id, direction, state, created_at, updated_at, expires_at)
                    VALUES (?, 'in','identity_pending',?,?,?)""",
                    (row, now.isoformat(), now.isoformat(), (now+datetime.timedelta(days=1)).isoformat()))
                fixture.commit()
                def state():
                    return fixture.execute("SELECT state,out_operation_json FROM migration WHERE id=?", (row,)).fetchone()
                def post(path):
                    return portal("/account/migrate/"+path,"fixture",cookies)[0]
                assert post("identity/submit") == 303
                assert not Directory.writes and state() == ("identity_pending",None)
                assert post("identity/cancel") == 303
                assert state() == ("verified",None)
                fixture.execute("""UPDATE migration SET state='identity_pending',out_operation_json='{}'
                    WHERE id=?""",(row,))
                fixture.commit()
                for path in ("identity/cancel","abandon"):
                    assert post(path) == 303
                    assert state() == ("identity_pending","{}")
                fixture.execute("DELETE FROM migration WHERE id=?",(row,))
            fixture.close()
            code = rpc("createInviteCode", {"useCount":1}, "Basic " + base64.b64encode(("admin:"+admin).encode()).decode())
            assert "code" in code, code
            info = dict(handle=host, email="test@example.org", inviteCode=code["code"], password=secrets.token_urlsafe(30))
            assert rpc("createAccount",dict(info,did="did:web:example.org")).get("error")=="InvalidDid"
            assert "error" in rpc("createAccount", info) and not Directory.writes
            assert "error" in rpc("createAccount",dict(info,recoveryKey=recovery(True))) and not Directory.writes
            info["recoveryKey"] = recovery(secret=b"A"*64)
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
            fresh = rpc("createSession", {"identifier": host, "password": info["password"]})
            assert fresh.get("did") == result["did"], fresh.get("error")
            bearer = "Bearer " + fresh["accessJwt"]
            assert rpc("getSession", None, bearer)["handle"] == host
            write=rpc("com.atproto.repo.createRecord",dict(repo=result["did"],collection="app.bsky.feed.post",record=record),bearer)
            assert "uri" in write,write.get("message")
            if len(sys.argv) > 2:
                stop(server)
                env = dict(os.environ, SOLSTONE_JOURNAL=data)
                cli = [os.path.abspath(sys.argv[2]), "journal", "pds"]
                (Path(data)/"config/journal.json").write_text(json.dumps({"backup": {
                    "confirmed_recovery_key": True, "recovery_key": "A"*64}}))
                (root.parent / "instance.json").write_text(json.dumps({"host":host,"port":port}))
                (root / "control.json").unlink()
                (root / "control.json").write_text(json.dumps({"host":host,"recovery":info["recoveryKey"],
                                                              "jwt":config["jwt"],"admin":admin}))
                archive = Path(data) / "snapshot"
                db = sqlite3.connect(store / "data/accounts.sqlite")
                ref, = db.execute("SELECT signing_key_ref FROM account WHERE state='active'").fetchone()
                db.close()
                key = store / "data/keys" / (ref.removeprefix("file:") + ".key")
                missing = key.with_suffix(".missing")
                key.rename(missing)
                assert subprocess.run([*cli,"backup",archive], env=env, capture_output=True).returncode
                assert not archive.exists()
                missing.rename(key)
                subprocess.run([*cli,"backup",archive], env=env, check=True)
                root.rename(root.parent / "previous")
                (root.parent / "unused").touch()
                subprocess.run([*cli,"restore",archive], env=env, check=True)
                assert key.read_bytes() == (root.parent/"previous"/key.relative_to(root)).read_bytes()
                print("populated account snapshot, missing signing key refusal and restore passed")
            print("stale and moved restores fenced, valid restart accepted a write")
            print("one DID after lost response, offline audit and restart; session and claim proof passed")
        finally:
            stop(server)
            plc.shutdown()


if __name__ == "__main__":
    test(os.path.abspath(sys.argv[1]))
