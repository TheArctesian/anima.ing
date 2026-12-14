"""Stage the optional, pinned ARM64 runtime for a local Android build."""
import hashlib
from io import BytesIO
from pathlib import Path
import sys
import tarfile
import zipfile

here = Path(__file__).resolve().parent
desktop = here.parents[1]
stage = desktop.parents[1] / "target/android-proot"
gradle = desktop / "src-tauri/gen/android/app/build.gradle.kts"


def checked(path, expected):
    data = Path(path).read_bytes()
    if hashlib.sha256(data).hexdigest() != expected:
        raise SystemExit(f"Unexpected SHA-256 for {path}")
    return data


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


if len(sys.argv) not in (3, 4):
    raise SystemExit("usage: prepare-proot.py HOMEDROID_ARM64_APK ALPINE_MINIROOTFS_TAR_GZ [ALPINE_PACKAGE_DIR]")
if not gradle.is_file():
    raise SystemExit("Initialize the Tauri Android project first")

apk = checked(sys.argv[1], "c6cc8e7fc9150395e6c1f485e119baf1a8c6a1d88213ee5278e16737a510a637")
alpine = checked(sys.argv[2], "9bf70a7f18ea44094cbb5f70c58f9af129c8214745743db0e68e5502cc2ce773")
with zipfile.ZipFile(BytesIO(apk)) as package:
    for name in ("libproot.so", "libproot-loader.so"):
        write(stage / "jniLibs/arm64-v8a" / name, package.read("lib/arm64-v8a/" + name))
with tarfile.open(fileobj=BytesIO(alpine), mode="r:gz") as archive:
    for name in ("bin/busybox", "lib/ld-musl-aarch64.so.1"):
        write(stage / "assets/alpine" / name, archive.extractfile("./" + name).read())

packages = {
    "valkey": ("valkey-9.0.8-r0.apk", "usr/bin/valkey-server",
               "b5ce6a54b19512a1dfaab3e55bc350eea677e352a93dbd9c697a85ac07ab19ea"),
    "caddy": ("caddy-2.11.9-r0.apk", "usr/sbin/caddy",
              "ce25c8f471793ba5482231106299d05878f47e8451fb49c9487e67a340bed85b"),
}
for name, (filename, path, digest) in packages.items():
    target = stage / "assets/servers" / name
    target.unlink(missing_ok=True)
    if len(sys.argv) == 4:
        data = checked(Path(sys.argv[3]) / filename, digest)
        with tarfile.open(fileobj=BytesIO(data), mode="r:gz", ignore_zeros=True) as archive:
            entry = archive.getmember(path)
            if not entry.isfile():
                raise SystemExit(f"Missing executable {path}")
            write(target, archive.extractfile(entry).read())

# Android executes PRoot and its loader from nativeLibraryDir. The application
# module owns extraction, so the library cannot configure it for the final APK.
marker = "// Anima optional PRoot packaging"
if marker not in gradle.read_text():
    with gradle.open("a") as build:
        build.write("""
// Anima optional PRoot packaging
if (System.getenv("ANIMA_PROOT") == "1") {
    android.packaging.jniLibs.useLegacyPackaging = true
    android.packaging.jniLibs.keepDebugSymbols.add("**/libproot*.so")
}
""")
print(f"Staged {stage}. Build with ANIMA_PROOT=1.")
