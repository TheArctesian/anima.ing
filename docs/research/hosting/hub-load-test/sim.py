"""Simulated devices and one open dashboard for the load test of one hub.

Each device is made with `createDevice` (default check on) and `enrolDaemon`, enrols with
`POST /daemon/v1/enrol`, then pushes one point every 10 seconds on the rules of K8 Section 7.
The number of devices follows the file `$CTL/target`. Every request is written to
`$OUT/requests.csv` as `epoch,kind,status,milliseconds,devices`.
"""

import asyncio
import json
import math
import os
import random
import re
import time
from datetime import datetime, timezone
from pathlib import Path

from hubwire import Peer, Subscriber

SOCKET = os.environ.get("LINK_SOCKET", "/run/anima/link.sock")
CLOUD_KEY = os.environ["ANIMA_LOADTEST_CLOUD_KEY"]
ORIGIN = os.environ.get("PUBLIC_ORIGIN", "https://hub.loadtest.test")
CTL = Path(os.environ.get("CTL", "/ctl"))
OUT = Path(os.environ.get("OUT", "/out"))
CLIENT = Path(os.environ.get("CLIENT", "/client"))
DASHBOARD_EVERY = float(os.environ.get("DASHBOARD_EVERY", "15"))
# A path with `{number}`: each device then pushes through the socket of its own `anima-link device`.
DEVICE_SOCKETS = os.environ.get("DEVICE_SOCKETS", "")
# The host of each device, which its default ping check reaches (compose service `pingee`).
PING_HOST = os.environ.get("PING_HOST", "10.213.0.9")
OPERATOR = 0xFFFF  # the link address of the computer that holds the dashboard

# One typical Linux server: 2 mounts, 1 interface, 1 drive, no GPU (K8 Section 4).
SERIES = [{"kind": kind} for kind in
          ("cpu_percent", "memory_percent", "memory_bytes", "uptime_seconds", "load_1", "load_5", "load_15")]
SERIES += [{"kind": kind, "label": mount} for mount in ("/", "/boot") for kind in ("disk_percent", "disk_bytes")]
SERIES += [{"kind": kind, "label": "eth0"} for kind in ("network_in_bps", "network_out_bps")]
SERIES += [{"kind": kind, "label": "nvme0n1"} for kind in ("disk_read_bps", "disk_write_bps", "disk_busy_percent")]

FIRST_BATCH = {
    "gpus": [],
    "drives": [{"name": "nvme0n1", "kind": "nvme", "sizeBytes": 512110190592, "mounts": ["/", "/boot"]}],
    "inventory": {"architecture": "x86_64", "os": "linux", "osVersion": "13",
                  "tools": [{"name": "git", "version": "2.47.3"}, {"name": "docker", "version": "29.4.0"}],
                  "buildTargets": []},
    "hardware": {"systemMemoryBytes": 16777216000, "freeDiskBytes": 214748364800,
                 "cpuFeatures": ["sse4.2", "avx", "avx2", "fma"], "backends": [{"name": "cpu"}]},
}

devices = []
state = {"devices": 0, "target": 0, "errors": 0, "ws_events": 0, "note": ""}
rows = []


def record(kind, status, started):
    rows.append(f"{time.time():.3f},{kind},{status},{(time.perf_counter() - started) * 1000:.1f},{len(devices)}\n")


def stamp(epoch):
    return datetime.fromtimestamp(epoch, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def documents():
    """The dashboard's own GraphQL documents, read from the client's sources."""
    blocks = {}
    for path in ("devices/api.ts", "checks/api.ts", "web-interfaces/api.ts"):
        for block in re.findall(r"graphql\(`(.*?)`\)", (CLIENT / path).read_text(), re.S):
            for kind, name in re.findall(r"^\s*(query|subscription|fragment) (\w+)", block, re.M):
                blocks.setdefault(name, block)

    def whole(name):
        text, done = blocks[name], set()
        while missing := [spread for spread in re.findall(r"\.\.\.(\w+)", text)
                          if spread not in done and f"fragment {spread} " not in text]:
            done.add(missing[0])
            text += blocks[missing[0]]
        return text

    names = ("Devices", "Tags", "Sites", "DeviceStatusChanged", "CardReadingsAdded", "HeartbeatAdded")
    return {name: whole(name) for name in names}


class Hub:
    """The dashboard's session: signed in as a browser of the account (HMD-061)."""

    def __init__(self):
        self.peer = Peer(SOCKET, OPERATOR)
        self.headers = [("Origin", ORIGIN)]

    async def graphql(self, query, variables=None, timeout=60.0):
        body = json.dumps({"query": query, "variables": variables or {}}).encode()
        status, headers, content = await self.peer.request("POST", "/graphql", body, self.headers, timeout)
        answer = json.loads(content or b"{}")
        if status != 200 or answer.get("errors"):
            raise RuntimeError(f"graphql {status}: {json.dumps(answer.get('errors'))[:300]}")
        return answer["data"], headers

    async def sign_in(self):
        self.headers = [("Origin", ORIGIN)]
        data, _ = await self.graphql("mutation($k: String!) { hostedBrowserTicket(cloudKey: $k) { ticket } }",
                                     {"k": CLOUD_KEY})
        _, headers = await self.graphql("mutation($t: String!) { hostedBrowserSignIn(ticket: $t) { expiresAt } }",
                                        {"t": data["hostedBrowserTicket"]["ticket"]})
        cookie = next(value for name, value in headers if name.lower() == "set-cookie")
        self.headers = [("Origin", ORIGIN), ("Cookie", cookie.split(";")[0])]


def device_peer(number):
    if DEVICE_SOCKETS:
        return Peer(DEVICE_SOCKETS.format(number=number), None)
    return Peer(SOCKET, number)


class Device:
    def __init__(self, number, identifier, token):
        self.number, self.id, self.token = number, identifier, token
        self.peer = device_peer(number)
        self.first = True
        self.pending = []
        self.values = {"cpu": random.uniform(2, 30), "memory": random.uniform(20, 70),
                       "disk": random.uniform(20, 60), "up": random.randint(1000, 5_000_000)}

    def point(self, at):
        v = self.values
        v["cpu"] = min(100, max(0, v["cpu"] + random.uniform(-3, 3)))
        v["memory"] = min(100, max(0, v["memory"] + random.uniform(-0.5, 0.5)))
        v["up"] += 10
        load = v["cpu"] / 25
        means = [v["cpu"], v["memory"], v["memory"] * 1.6e8, v["up"], load, load * 0.9, load * 0.8,
                 v["disk"], v["disk"] * 5e9, 31.0, 3.1e8, random.uniform(1e3, 2e6), random.uniform(1e3, 5e5),
                 random.uniform(0, 4e6), random.uniform(0, 9e6), random.uniform(0, 40)]
        means = [round(value, 3) for value in means]
        highest = [min(100, round(means[0] * 1.4, 3))] + [None] * (len(means) - 1)
        return {"at": stamp(at), "mean": means, "max": highest}

    def batch(self):
        body = {"device": self.id, "daemonVersion": "0.0.0-loadtest", "series": SERIES, "points": self.pending[:60]}
        if self.first:
            body.update(FIRST_BATCH)
        return json.dumps(body, separators=(",", ":")).encode()

    async def run(self):
        """One push every 10 seconds, with the daemon's buffer and back-off (K8 Section 7)."""
        offset = random.uniform(0, 9.9)
        pause = 0
        while True:
            now = time.time()
            window = math.floor((now - offset) / 10 + 1) * 10
            await asyncio.sleep(pause if pause else max(0, window + offset - now))
            at = math.floor(time.time() / 10) * 10
            if not self.pending or self.pending[-1]["at"] != stamp(at):
                self.pending = (self.pending + [self.point(at)])[-354:]
            started = time.perf_counter()
            sent = self.pending[:60]
            try:
                status, _, _ = await self.peer.request("POST", "/daemon/v1/push", self.batch(),
                                                       [("Authorization", f"Bearer {self.token}")])
            except (OSError, asyncio.TimeoutError, asyncio.IncompleteReadError):
                status = 0
            record("push", status, started)
            if status in (200, 204, 400, 422):
                self.first = self.first and status not in (200, 204)
                self.pending = self.pending[len(sent):]
                pause = 0
            else:
                state["errors"] += 1
                pause = min(60, max(2, pause * 2)) * random.uniform(0.8, 1.2)


async def enrol(hub, site, number):
    data, _ = await hub.graphql("mutation($i: CreateDeviceInput!) { createDevice(input: $i) { id } }",
                                {"i": {"siteId": site, "name": f"sim-{number:04d}", "host": PING_HOST,
                                       "kind": "server", "os": "LINUX", "addDefaultCheck": True}})
    identifier = data["createDevice"]["id"]
    data, _ = await hub.graphql("mutation($d: ID!) { enrolDaemon(deviceId: $d) { code } }", {"d": identifier})
    peer = device_peer(number)
    body = json.dumps({"code": data["enrolDaemon"]["code"]}).encode()
    status, _, content = await peer.request("POST", "/daemon/v1/enrol", body, timeout=30)
    peer.close()
    if status != 200:
        raise RuntimeError(f"enrol {status}: {content[:200]!r}")
    return {"number": number, "id": identifier, "token": json.loads(content)["token"]}


async def site_of(hub):
    data, _ = await hub.graphql("{ sites { id name } }")
    for site in data["sites"]:
        if site["name"] == "Load test":
            return site["id"]
    data, _ = await hub.graphql('mutation { createSite(name: "Load test", subnet: "10.213.0.0/24") { id } }')
    return data["createSite"]["id"]


async def provision(hub):
    kept_file = CTL / "devices.json"
    kept = json.loads(kept_file.read_text()) if kept_file.exists() else []
    tasks = set()

    def start(entry):
        device = Device(entry["number"], entry["id"], entry["token"])
        devices.append(device)
        tasks.add(asyncio.create_task(device.run()))

    site = None
    while True:
        target_file = CTL / "target"
        state["target"] = int(target_file.read_text().strip() or 0) if target_file.exists() else 0
        if len(devices) < state["target"]:
            if len(devices) < len(kept):
                start(kept[len(devices)])
                continue
            try:
                site = site or await site_of(hub)
                entry = await enrol(hub, site, len(kept) + 1)
                kept.append(entry)
                kept_file.write_text(json.dumps(kept))
                start(entry)
                continue
            except Exception as error:  # the hub is busy or down: tell it and try again
                state["note"] = f"provision: {type(error).__name__}: {error}"[:400]
                state["errors"] += 1
                hub.peer.close()
                if "UNAUTHENTICATED" in str(error) or "Sign in" in str(error):
                    await sign_in_again(hub)
        await asyncio.sleep(1)


async def sign_in_again(hub):
    try:
        await hub.sign_in()
    except Exception as error:  # the hub is down: the next error asks again
        state["note"] = f"sign-in: {type(error).__name__}: {error}"[:400]
        hub.peer.close()


async def dashboard(hub, docs):
    """What the device list loads, again every DASHBOARD_EVERY seconds."""
    reads = (("devices", docs["Devices"], {"first": 200}), ("tags", docs["Tags"], None),
             ("sites", docs["Sites"], None))
    while True:
        begun = time.time()
        for kind, document, variables in reads:
            started = time.perf_counter()
            try:
                await hub.graphql(document, variables)
                record(kind, 200, started)
            except Exception as error:
                record(kind, 0, started)
                state["note"] = f"{kind}: {type(error).__name__}: {error}"[:400]
                hub.peer.close()
                if "UNAUTHENTICATED" in str(error) or "Sign in" in str(error):
                    await sign_in_again(hub)
        await asyncio.sleep(max(1, DASHBOARD_EVERY - (time.time() - begun)))


async def live(hub, docs):
    """The device list's live subscriptions, on one WebSocket."""
    subscriptions = [docs["DeviceStatusChanged"], docs["CardReadingsAdded"], docs["HeartbeatAdded"]]

    def event(message):
        state["ws_events"] += 1
        if message["type"] == "error":
            state["note"] = f"subscription: {json.dumps(message.get('payload'))[:300]}"

    while True:
        try:
            await Subscriber(SOCKET, OPERATOR, hub.headers).run(subscriptions, event)
        except Exception as error:
            state["note"] = f"websocket: {type(error).__name__}: {error}"[:400]
        await asyncio.sleep(5)


async def write_out():
    OUT.mkdir(parents=True, exist_ok=True)
    while True:
        await asyncio.sleep(2)
        with (OUT / "requests.csv").open("a") as log:
            log.writelines(rows)
        rows.clear()
        state["devices"] = len(devices)
        (CTL / "status.json").write_text(json.dumps(state))


async def main():
    docs = documents()
    hub = Hub()
    while True:
        try:
            await hub.sign_in()
            break
        except Exception as error:
            print(f"waiting for the hub: {type(error).__name__}: {error}", flush=True)
            hub.peer.close()
            await asyncio.sleep(2)
    print("signed in", flush=True)
    operator = Hub()
    operator.headers = hub.headers
    await asyncio.gather(provision(operator), dashboard(hub, docs), live(hub, docs), write_out())


if __name__ == "__main__":
    asyncio.run(main())
