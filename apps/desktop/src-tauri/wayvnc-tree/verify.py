"""Refuse a private runtime that needs missing libraries or a newer Linux baseline."""
import pathlib
import re
import subprocess
import sys

SYSTEM = re.compile(r"^(lib(c|m|pthread|dl|rt)\.so\.[0-9]+|ld-linux[^/]*)$")


def verify(tree):
    for path in [*(tree / "bin").iterdir(), *(tree / "lib").iterdir()]:
        dynamic = subprocess.check_output(["readelf", "-d", str(path)], text=True)
        for name in re.findall(r"\(NEEDED\).*?\[(.*?)\]", dynamic):
            if not SYSTEM.fullmatch(name) and not (tree / "lib" / name).is_file():
                raise ValueError(f"{path.name} needs an unbundled library: {name}")
        expected = "$ORIGIN/../lib" if path.parent.name == "bin" else "$ORIGIN"
        searched = re.findall(r"\((?:RUNPATH|RPATH)\).*?\[(.*?)\]", dynamic)
        if searched != [expected]:
            raise ValueError(f"{path.name} does not use only its private library folder")
        versions = subprocess.check_output(["readelf", "--version-info", str(path)], text=True)
        if any(tuple(map(int, version.split("."))) > (2, 35) for version in re.findall(r"\bGLIBC_([0-9.]+)", versions)):
            raise ValueError(f"{path.name} needs glibc newer than 2.35; build on Ubuntu 22.04")
        loaded = subprocess.check_output(["ldd", str(path)], text=True)
        if "not found" in loaded:
            raise ValueError(f"{path.name} has an unresolved dependency")
    subprocess.run([str(tree / "bin" / "wayvnc"), "--version"], check=True)
    subprocess.run([str(tree / "bin" / "wayvncctl"), "--version"], check=True)


if __name__ == "__main__":
    verify(pathlib.Path(sys.argv[1]))
