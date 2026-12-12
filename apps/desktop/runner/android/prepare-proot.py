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


if len(sys.argv) != 3:
    raise SystemExit("usage: prepare-proot.py HOMEDROID_ARM64_APK ALPINE_MINIROOTFS_TAR_GZ")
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
