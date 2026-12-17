"""Run on the operator's Mac. The disposable guest alone can open its JIT envelope."""
import base64
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import uuid

API = "repos/TheArctesian/anima.ing/actions/runners"
LABELS = ["self-hosted", "Linux", "X64", "anima-linux-vm"]


def run(*args, data=None):
    return subprocess.run(args, input=data, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                          check=True, timeout=60).stdout


def register(device, folder, temp, online):
    prefix = "anima-linux-" + str(uuid.UUID(device))[:8] + "-"
    if any(name.startswith(prefix) for name in online):
        return
    root = f"{uuid.UUID(device)}:{folder}/"
    cert = temp / "request"
    run("anima", "files", "get", "--no-input", root + "request", cert)
    if cert.stat().st_size > 6144:
        raise ValueError("Invalid request")
    nonce = hashlib.sha256(cert.read_bytes()).hexdigest()
    name = prefix + nonce[:12]
    run("openssl", "x509", "-in", cert, "-checkend", "300", "-noout")
    config = json.loads(run("gh", "api", "-X", "POST", API + "/generate-jitconfig", "-f",
                            "name=" + name, "-F", "runner_group_id=1", "-f", "work_folder=_work",
                            *["--raw-field=labels[]=" + label for label in LABELS]))
    try:
        encrypted = run("openssl", "cms", "-encrypt", "-binary", "-outform", "DER", "-aes256", cert,
                        data=config["encoded_jit_config"].encode() + b"\n")
        reply = temp / (nonce + ".cms")
        reply.write_bytes(base64.b64encode(encrypted) + b"\n")
        run("anima", "files", "put", "--no-input", reply, root + reply.name)
    except BaseException:
        run("gh", "api", "-X", "DELETE", API + "/" + str(int(config["runner"]["id"])))
        raise
    print(name, "registration delivered", flush=True)


if __name__ == "__main__":
    os.umask(0o077)
    active = {item["name"] for item in json.loads(run("gh", "api", API + "?per_page=100"))["runners"]
              if item["status"] == "online"}
    for target in sys.argv[1:]:
        with tempfile.TemporaryDirectory() as tmp:
            try:
                register(*target.split(":", 1), Path(tmp), active)
            except (subprocess.SubprocessError, ValueError, OSError) as error:
                print(target[:8], "registration deferred", type(error).__name__, flush=True)
