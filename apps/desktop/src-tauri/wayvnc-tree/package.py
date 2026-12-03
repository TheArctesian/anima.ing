"""Collect the runtime closure and its exact redistribution material (LVS-018)."""
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys

RECIPE_FILES = ("build.sh", "prepare.py", "package.py", "verify.py", "sources.json", "README.md")

SYSTEM = re.compile(r"^(lib(c|m|pthread|dl|rt)\.so\.[0-9]+|ld-linux[^/]*)$")


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def owner(path):
    for candidate in [path, pathlib.Path("/") / str(path).removeprefix("/usr/")]:
        found = subprocess.run(["dpkg-query", "-S", str(candidate)], text=True, capture_output=True)
        if found.returncode == 0:
            return found.stdout.split(": ", 1)[0]
    raise ValueError(f"No distribution package owns {path}")


def closure(binary):
    result = {}
    for line in output("ldd", str(binary)).splitlines():
        if "not found" in line:
            raise ValueError(line)
        match = re.match(r"\s*(\S+) => (/\S+)", line)
        if match and not SYSTEM.fullmatch(match[1]):
            result[match[1]] = pathlib.Path(match[2]).resolve()
    return result


def package_notice(package, tree):
    plain = package.split(":")[0]
    folder = tree / "licences" / plain
    folder.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(pathlib.Path("/usr/share/doc") / plain / "copyright", folder / "copyright")
    fields = output("dpkg-query", "-W", "-f=${Version}\\t${source:Package}\\t${source:Version}", package).split("\t")
    version, source, source_version = fields
    return {"package": package, "version": version, "source": source, "sourceVersion": source_version}


def corresponding_sources(packages, tree):
    folder = tree / "sources" / "distribution"
    folder.mkdir(parents=True)
    sources = sorted({f"{package['source']}={package['sourceVersion']}" for package in packages})
    for source in sources:
        subprocess.run(["apt-get", "source", "--download-only", "--only-source", source], cwd=folder, check=True)
    return {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in folder.iterdir() if path.is_file()}


def collect(recipe, work, tree):
    libraries, packages = {}, set()
    for name in ["wayvnc", "wayvncctl"]:
        source = work / "install" / "bin" / name
        shutil.copy2(source, tree / "bin" / name)
        libraries.update(closure(source))
    for name, source in libraries.items():
        shutil.copy2(source, tree / "lib" / name)
        if not source.is_relative_to(work):
            packages.add(owner(source))
    packages.add("xkb-data")
    shutil.copytree("/usr/share/X11/xkb", tree / "share" / "X11" / "xkb")
    shutil.copytree("/usr/share/common-licenses", tree / "licences" / "common-licenses")
    notices = [package_notice(package, tree) for package in sorted(packages)]
    hashes = corresponding_sources(notices, tree)
    pins = json.loads((recipe / "sources.json").read_text())
    for name in pins:
        shutil.copytree(work / "src" / name, tree / "sources" / name)
        shutil.copy2(work / "src" / name / "COPYING", tree / "licences" / (name + ".txt"))
    return {"sources": pins, "distribution": notices, "sourceArchives": hashes}


def package(recipe, work):
    tree = work / "tree"
    if tree.exists():
        shutil.rmtree(tree)
    for part in ["bin", "lib", "licences", "sources"]:
        (tree / part).mkdir(parents=True, exist_ok=True)
    manifest = collect(recipe, work, tree)
    (tree / "sources" / "build").mkdir()
    for name in RECIPE_FILES:
        shutil.copy2(recipe / name, tree / "sources" / "build" / name)
    for path in [*(tree / "bin").iterdir(), *(tree / "lib").iterdir()]:
        subprocess.run(["strip", str(path)], check=True)
        rpath = "$ORIGIN/../lib" if path.parent.name == "bin" else "$ORIGIN"
        subprocess.run(["patchelf", "--set-rpath", rpath, str(path)], check=True)
    manifest["compiler"] = output("cc", "--version").splitlines()[0]
    manifest["meson"] = output("meson", "--version")
    manifest["recipe"] = {name: hashlib.sha256((recipe / name).read_bytes()).hexdigest() for name in RECIPE_FILES}
    manifest["files"] = {str(path.relative_to(tree)): hashlib.sha256(path.read_bytes()).hexdigest() for folder in ["bin", "lib"] for path in (tree / folder).iterdir()}
    (tree / "MANIFEST.json").write_text(json.dumps(manifest, indent=2) + "\n")
    (tree / "STAMP").write_text("Anima private WayVNC runtime\n")


if __name__ == "__main__":
    package(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))
