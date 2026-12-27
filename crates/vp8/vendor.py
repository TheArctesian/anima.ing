#!/usr/bin/env python3
"""Writes `libvpx/` and `config/` from an unpacked release of libvpx: the VP8 part and nothing else.

    crates/vp8/vendor.py FOLDER_OF_LIBVPX

It runs the `configure` of libvpx, so that `build.rs` need not: that needs a shell, perl and make, and Windows has none
of them. It needs `nasm` for the configuration of x86-64. No file of libvpx is changed. After a new release, set
`RELEASE` in `src/lib.rs`, and run the tests of this crate and the lab of `anima-gateway`.
"""

import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ONLY_VP8 = """--enable-vp8 --disable-vp9 --disable-postproc --disable-examples --disable-tools --disable-docs
    --disable-install-docs --disable-unit-tests --disable-libyuv --disable-webm-io --enable-pic --enable-realtime-only
    --enable-multithread --disable-spatial-resampling""".split()
TARGETS = {
    "x86_64": ["--target=x86_64-linux-gcc", "--disable-avx512"],
    # Each 64-bit ARM processor has NEON, so nothing is looked up when the program runs.
    "arm64": ["--target=arm64-linux-gcc", "--disable-runtime-cpu-detect", "--disable-neon-dotprod",
              "--disable-neon-i8mm", "--disable-sve", "--disable-sve2"],
    "generic": ["--target=generic-gnu"],
}
# `configure` for Linux leaves these out. Visual C++ has no other way to set the precision of the x87 unit.
ALSO = {"x86_64": ["vpx_ports/float_control_word.asm"]}
MADE = ["vp8_rtcd.h", "vpx_dsp_rtcd.h", "vpx_scale_rtcd.h", "vpx_version.h"]
TEXTS = ["LICENSE", "PATENTS", "AUTHORS", "third_party/x86inc/LICENSE"]
# `configure` only asks whether the compiler works, and this one says yes for a processor that has no compiler here.
STAND_IN = """#!/bin/sh
out=; before=
for word in "$@"; do [ "$before" = -o ] && out=$word; before=$word; done
[ -z "$out" ] || : > "$out"
"""
INCLUDE = re.compile(r'^\s*[#%]\s*include\s+"([^"]+)"', re.M)


def configured(libvpx, work, name, options):
    """The folder with the headers that libvpx makes for a target, and the sources that it builds for it."""
    folder = work / name
    folder.mkdir()
    tools = {}
    if name == "arm64":
        stand_in = work / "cc"
        stand_in.write_text(STAND_IN)
        stand_in.chmod(0o755)
        tools = [f"{tool}={stand_in}" for tool in ("CC", "CXX", "LD", "AR", "AS")]
    run = lambda *command: subprocess.run(command, cwd=folder, check=True, capture_output=True, text=True).stdout
    run("env", *tools, "sh", str(libvpx / "configure"), *options, *ONLY_VP8)
    run("make", "vpx_config.asm", *MADE)
    objects = re.findall(r"([\w/.]+\.(?:c|asm))\.o\b", run("make", "-n"))
    return folder, sorted({source for source in objects if source != "vpx_config.c"} | set(ALSO.get(name, [])))


def with_includes(libvpx, sources):
    """`sources` with each file of libvpx that they include."""
    found, waiting = set(), list(sources)
    while waiting:
        file = waiting.pop()
        if file in found:
            continue
        found.add(file)
        for include in INCLUDE.findall((libvpx / file).read_text()):
            near = str(pathlib.PurePosixPath(file).parent / include)
            waiting += [place for place in (include, near) if (libvpx / place).is_file()][:1]
    return found


def for_each_system(config):
    """The one difference between the systems: Windows has neither of these two headers."""
    made, count = re.subn(
        r"#define HAVE_PTHREAD_H 1\n#define HAVE_UNISTD_H 1\n",
        "#ifdef _WIN32\n#define HAVE_PTHREAD_H 0\n#define HAVE_UNISTD_H 0\n#else\n"
        "#define HAVE_PTHREAD_H 1\n#define HAVE_UNISTD_H 1\n#endif\n",
        config,
    )
    assert count == 1, "vpx_config.h has a new form"
    return made


def main():
    libvpx = pathlib.Path(sys.argv[1]).resolve()
    for folder in ("libvpx", "config"):
        shutil.rmtree(HERE / folder, ignore_errors=True)
    every = set(TEXTS)
    with tempfile.TemporaryDirectory() as work:
        for name, options in TARGETS.items():
            made, sources = configured(libvpx, pathlib.Path(work), name, options)
            every |= with_includes(libvpx, sources + ["vpx/vp8cx.h", "vpx/vp8dx.h"])
            config = HERE / "config" / name
            config.mkdir(parents=True)
            (config / "sources.txt").write_text("\n".join(sources) + "\n")
            (config / "vpx_config.h").write_text(for_each_system((made / "vpx_config.h").read_text()))
            for file in MADE + (["vpx_config.asm"] if name == "x86_64" else []):
                shutil.copyfile(made / file, config / file)
    for file in sorted(every):
        place = HERE / "libvpx" / file
        place.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(libvpx / file, place)


main()
