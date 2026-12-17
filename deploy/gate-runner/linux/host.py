"""One unprivileged KVM guest per job. The host handles only encrypted envelopes."""
import base64
import hashlib
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time

ROOT = Path.home() / ".local/share/anima-build"
BASE = ROOT / "jammy.img"
EXPECTED = "9d01286c70ac21a4ba3753e207d972644c4da213d1e71daa26e5544e94a25c91"


def disk(folder):
    with BASE.open("rb") as image:
        digest = hashlib.sha256()
        for block in iter(lambda: image.read(1048576), b""):
            digest.update(block)
    if digest.hexdigest() != EXPECTED or shutil.disk_usage(ROOT).free < 110 * 1024**3:
        raise RuntimeError("Wrong Ubuntu image or less than 110 GiB free")
    subprocess.run(["qemu-img", "create", "-f", "qcow2", "-F", "qcow2", "-b",
                    BASE, folder / "job.qcow2", "96G"], check=True)


def register(channel, folder, guest):
    channel.settimeout(1200)
    stream = channel.makefile("rb")
    if stream.readline(64).strip() != b"preparing":
        raise RuntimeError("Guest failed to start")
    print("Preparing guest", flush=True)
    cert = base64.b64decode(stream.readline(8192).strip(), validate=True)
    if not cert.startswith(b"-----BEGIN CERTIFICATE-----"):
        raise RuntimeError("Guest failed to prepare")
    nonce = hashlib.sha256(cert).hexdigest()
    reply = ROOT / (nonce + ".cms")
    (folder / "request").write_bytes(cert)
    (folder / "request").replace(ROOT / "request")
    print("Ready for registration", flush=True)
    try:
        for _ in range(600):
            if guest.poll() is not None:
                raise RuntimeError("Guest exited")
            if reply.exists() and reply.stat().st_size < 131072:
                data = reply.read_bytes()
                if data.endswith(b"\n"):
                    base64.b64decode(data[:-1], validate=True)
                    channel.sendall(data)
                    print("Registration delivered", flush=True)
                    return
            time.sleep(2)
        raise TimeoutError("No controller reply")
    finally:
        (ROOT / "request").unlink(missing_ok=True)
        reply.unlink(missing_ok=True)


def run(folder):
    disk(folder)
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(str(folder / "port"))
        listener.listen(1)
        listener.settimeout(240)
        args = ["qemu-system-x86_64", "-enable-kvm", "-cpu", "host", "-smp", "10", "-m", "16384",
                "-nodefaults", "-display", "none", "-no-reboot", "-serial", "file:boot.log",
                "-drive", "file=job.qcow2,if=virtio,format=qcow2,discard=unmap",
                "-drive", f"file={ROOT}/seed.iso,format=raw,media=cdrom,readonly=on",
                "-nic", "user,model=virtio-net-pci", "-device", "virtio-serial-pci",
                "-chardev", "socket,id=pipe,path=port", "-device",
                "virtserialport,chardev=pipe,name=ing.anima.runner"]
        with subprocess.Popen(args, cwd=folder) as guest:
            try:
                with listener.accept()[0] as channel:
                    register(channel, folder, guest)
                    if guest.wait():
                        raise RuntimeError("Guest failed")
            finally:
                if guest.poll() is None:
                    guest.kill()


if __name__ == "__main__":
    os.umask(0o077)
    os.chdir(ROOT)
    (ROOT / "request").unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT, prefix="vm-") as path:
        run(Path(path))
