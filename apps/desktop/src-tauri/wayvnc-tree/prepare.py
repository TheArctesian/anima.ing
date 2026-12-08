"""Fetch the immutable sources before any source build runs (LVS-018)."""
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys


def prepare(recipe, work):
    pins = json.loads((recipe / "sources.json").read_text())
    archives = work / "archives"
    archives.mkdir(parents=True, exist_ok=True)
    for name, pin in pins.items():
        if not re.fullmatch(r"[a-z]+", name) or not re.fullmatch(r"[a-f0-9]{40}", pin["commit"]):
            raise ValueError("invalid source pin")
        archive = archives / (name + ".tar.gz")
        if not archive.exists():
            url = f"https://codeload.github.com/any1/{name}/tar.gz/{pin['commit']}"
            subprocess.run(["curl", "-q", "--fail", "--silent", "--show-error", "--location", "--output", str(archive), url], check=True)
        if hashlib.sha256(archive.read_bytes()).hexdigest() != pin["sha256"]:
            raise ValueError(f"{name}: source archive does not match its pin")
        target = work / "src" / name
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True)
        subprocess.run(["tar", "-xf", str(archive), "--strip-components=1", "-C", str(target)], check=True)


if __name__ == "__main__":
    prepare(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
