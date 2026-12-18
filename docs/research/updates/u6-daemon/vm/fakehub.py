#!/usr/bin/env python3
"""U6-daemon VM run: a hub that answers the routes of K8 that the update needs, on the link socket.

It runs in the disposable VM only, as the account of the daemon, on the socket that the link would make
(`/var/lib/anima-daemon/link.sock`, K8 Section 1). It enrols the daemon, answers each push with the
`update` instruction that the harness sets in `want.json`, serves the signed releases from `releases/`,
and writes each push to `pushes.jsonl` without the token (LOG-007). `refuse.txt` names a version whose
pushes get 503, so that a version under its check never has a push accepted (`no_check`).
"""
import http.server
import json
import os
import secrets
import socketserver
import time
import uuid

HOME = "/var/lib/anima-fakehub"
SOCKET = "/var/lib/anima-daemon/link.sock"
DEVICE = str(uuid.uuid4())


def read(name, default=None):
    try:
        with open(os.path.join(HOME, name)) as source:
            return json.load(source) if name.endswith(".json") else source.read().strip()
    except (OSError, ValueError):
        return default


def log(row):
    with open(os.path.join(HOME, "pushes.jsonl"), "a") as sink:
        sink.write(json.dumps(row) + "\n")


def instruction(batch):
    """The `Accepted` of K8 Section 8.2, or None for 204."""
    want = read("want.json")
    update = batch.get("update")
    if not want or update is None or batch.get("daemonVersion") == want["version"]:
        return None
    last = update.get("last") or {}
    if last.get("version") == want["version"] and not want.get("again"):
        if last.get("result") == "refused" or (last.get("result") == "rolled_back" and last.get("tries", 0) >= 2):
            return None
    return {"update": {"version": want["version"], "again": bool(want.get("again"))}}


class Hub(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def address_string(self):
        return "link"

    def log_message(self, *args):
        pass

    def answer(self, status, body=b"", kind="application/json"):
        self.send_response(status)
        if body or status != 204:
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if body:
            self.wfile.write(body)

    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        body = json.loads(self.rfile.read(length) or b"{}")
        route = self.path
        if route == "/daemon/v1/enrol":
            token = "anima_daemon_" + secrets.token_urlsafe(32)
            enrolled = {"device": DEVICE, "deviceName": "u6vm", "token": token, "expiresAt": "2030-01-01T00:00:00Z"}
            return self.answer(200, json.dumps(enrolled).encode())
        if route == "/daemon/v1/push":
            return self.push(body)
        if route in ("/daemon/v1/update/record", "/daemon/v1/update/file"):
            return self.release(route, body)
        log({"at": time.time(), "route": route, "status": 204})
        return self.answer(204)

    def push(self, batch):
        version = batch.get("daemonVersion")
        if version is not None and version == read("refuse.txt"):
            log({"at": time.time(), "route": "push", "daemonVersion": version, "update": batch.get("update"), "status": 503})
            return self.answer(503, json.dumps({"error": "UNAVAILABLE"}).encode())
        accepted = instruction(batch)
        log({"at": time.time(), "route": "push", "daemonVersion": version, "update": batch.get("update"),
             "updater": (batch.get("daemonBuild") or {}).get("updater"),
             "status": 200 if accepted else 204, "accepted": accepted})
        if accepted:
            return self.answer(200, json.dumps(accepted).encode())
        return self.answer(204)

    def release(self, route, asked):
        folder = os.path.join(HOME, "releases", os.path.basename(str(asked.get("version"))))
        log({"at": time.time(), "route": route, "asked": asked})
        if not os.path.isdir(folder) or asked.get("target") != "linux-x86_64":
            return self.answer(404, json.dumps({"error": "NO_RELEASE"}).encode())
        if route.endswith("record"):
            import base64
            with open(os.path.join(folder, "record"), "rb") as record, open(os.path.join(folder, "signature")) as sig:
                body = {"record": base64.b64encode(record.read()).decode(), "signature": sig.read()}
            return self.answer(200, json.dumps(body).encode())
        with open(os.path.join(folder, "file"), "rb") as file:
            return self.answer(200, file.read(), "application/octet-stream")


class Server(socketserver.ThreadingMixIn, socketserver.UnixStreamServer):
    daemon_threads = True


if __name__ == "__main__":
    if os.path.exists(SOCKET):
        os.unlink(SOCKET)
    os.umask(0o077)
    with Server(SOCKET, Hub) as server:
        server.serve_forever()
