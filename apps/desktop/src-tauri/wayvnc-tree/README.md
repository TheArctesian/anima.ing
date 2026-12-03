# Private WayVNC runtime

This recipe implements packaging for LVS-W1 (LVS-012 and LVS-018). It changes no
installed server, desktop configuration or package on the user's machine.

Build on Ubuntu 22.04, the Linux release baseline. A reproducible reference base
is `ubuntu@sha256:b000e69a50ff940390233025e7a337fb8469b509e2334fa4d018ac30f3e18cdb`.
The recipe records compiler, Meson, distribution package versions, source hashes
and recipe hashes in `MANIFEST.json`. It rejects a runtime that needs glibc newer
than 2.35. Source archive hashes in `sources.json` are checked before extraction.

The builder needs these packages:

```
build-essential ca-certificates curl meson ninja-build pkg-config patchelf
python3 dpkg-dev libdrm-dev libxkbcommon-dev libwayland-dev libjansson-dev
libpixman-1-dev libgnutls28-dev nettle-dev libgmp-dev zlib1g-dev
libturbojpeg0-dev xkb-data
```

Enable the matching Ubuntu `deb-src` repositories and update their indexes. The
recipe downloads the exact corresponding source packages of the libraries it
carries. An unavailable source package fails the build; it never omits the source.
Run, from the repository root:

```
sh apps/desktop/src-tauri/wayvnc-tree/build.sh /absolute/work /absolute/output
```

The output is a Tauri resource named `wayvnc`. Both the Linux trial/release script
and the in-app builder add it. It contains `bin/wayvnc`, `bin/wayvncctl`, private
shared libraries, keyboard layouts, notices, corresponding sources and the build
recipe. PAM, DMA-BUF, GBM and H.264 are disabled. JPEG, TLS and nettle are enabled.
The upstream unit and RFB authentication tests run before packaging.

The launcher sets `XKB_CONFIG_ROOT` to this tree's `share/X11/xkb` and removes
`LD_LIBRARY_PATH`, `LD_PRELOAD` and `XKB_CONFIG_EXTRA_PATH` inherited from the outer
AppImage or the user's shell. Every ELF uses only an origin-relative private
library path. The host's glibc and ELF loader remain system dependencies.

`licences/` carries the notices of the exact libraries in the tree, plus the
license texts referenced by Ubuntu's copyright files. `sources/distribution/`
holds their original source archives and Debian patches; `sources/` also holds
the pinned WayVNC, neatvnc and aml source. The libraries are dynamically linked:
a user can extract the AppImage, rebuild a library from those sources, replace
its file in the private `lib/` directory and run the extracted application.

The smoke check proves dependency closure and startup, not screen capture or
input. Those need the installed Hyprland and Guacamole checks of LVS-W3.
