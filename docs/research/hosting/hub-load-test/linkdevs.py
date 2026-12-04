"""Real `anima-link device` processes for the load test: what one joined device uses on the hub.

Joins as many computers to the link as `$CTL/links` asks for, each with its own
`anima-link device` and daemon socket in this container. The invites come from the hub
(`hostedDeviceInvite`), as the Anima.ing cloud gets them. `sim.py` then pushes through those
sockets (`DEVICE_SOCKETS=/tmp/d{number}/link.sock`).
"""

import asyncio
import json
import os
import shutil
import subprocess
from pathlib import Path

from sim import CLOUD_KEY, CTL, Hub

LINK = os.environ.get("ANIMA_LINK", "/linkbin/anima-link")


async def join(hub, number):
    data, _ = await hub.graphql(
        "mutation($k: String!, $n: String!) { hostedDeviceInvite(cloudKey: $k, name: $n) { invite } }",
        {"k": CLOUD_KEY, "n": f"link-{number:04d}"})
    folder = Path(f"/tmp/d{number}")
    state = folder / "state"
    shutil.rmtree(folder, ignore_errors=True)  # a join that failed left its folder
    state.mkdir(parents=True, mode=0o700)
    folder.chmod(0o700)
    joined = await asyncio.create_subprocess_exec(
        LINK, "join", "-state", str(state), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    said, _ = await asyncio.wait_for(joined.communicate((data["hostedDeviceInvite"]["invite"] + "\n").encode()), 60)
    if joined.returncode:
        raise RuntimeError(f"join {number}: {said.decode(errors='replace')[:300]}")
    log = (folder / "link.log").open("w")
    return await asyncio.create_subprocess_exec(
        LINK, "device", "-state", str(state), "-daemon-socket", str(folder / "link.sock"), stdout=log, stderr=log)


async def main():
    hub = Hub()
    await hub.sign_in()
    running = []
    wanted_file = CTL / "links"
    while True:
        wanted = int(wanted_file.read_text().strip() or 0) if wanted_file.exists() else 0
        if len(running) < wanted:
            try:
                running.append(await join(hub, len(running) + 1))
            except Exception as error:
                print(f"{type(error).__name__}: {error}"[:600], flush=True)
                await asyncio.sleep(5)
                hub.peer.close()
                await hub.sign_in()
        else:
            await asyncio.sleep(2)
        (CTL / "links-status.json").write_text(json.dumps(
            {"links": len(running), "alive": sum(process.returncode is None for process in running)}))


if __name__ == "__main__":
    asyncio.run(main())
