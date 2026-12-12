# Alpine Linux jobs on Android (M6-4)

This optional developer build runs three packaged BusyBox applets on ARM64 Android 8 or later. PRoot translates Linux process and filesystem operations. It shares Anima's Android UID and permissions. Treat every bundled program as trusted application code. The API accepts input bytes only. It exposes no shell, command arguments, package installation, user-selected paths or LAN listener.

## Build a local APK

Use the existing Android toolchain and a generated Tauri Android project. From the repository root, supply the [HomeDroid 1.2.0 ARM64 APK](https://github.com/sudiptacmd/homedroid/releases/download/v1.2.0/homedroid-1.2.0-arm64-v8a.apk) and [Alpine 3.24.2 aarch64 minirootfs](https://dl-cdn.alpinelinux.org/alpine/v3.24/releases/aarch64/alpine-minirootfs-3.24.2-aarch64.tar.gz) as local build inputs. No download occurs at runtime.

```sh
bun install --frozen-lockfile
bun run --cwd apps/desktop tauri android init --ci --skip-targets-install
python3 apps/desktop/runner/android/prepare-proot.py /path/to/homedroid-1.2.0-arm64-v8a.apk /path/to/alpine-minirootfs-3.24.2-aarch64.tar.gz
sh link/build-phone.sh aarch64-linux-android
ANIMA_PROOT=1 bun run --cwd apps/desktop tauri android build --ci --debug --target aarch64 --apk --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

The preparation script checks both SHA-256 digests, stages four files under target/android-proot and enables native library extraction in the generated application project for opt-in builds. Repeat preparation after regenerating the project. Omit ANIMA_PROOT to exclude the runtime and hide the Linux controls. The inputs come from [HomeDroid's PRoot build](https://github.com/sudiptacmd/homedroid/tree/v1.2.0/native) and Alpine's BusyBox and musl packages. Keep this build local pending source, license and distribution review. No third-party binary is checked in.

## Use the service

Enroll the Android node and open Settings → Runner capabilities → Start Alpine Linux jobs. The paired hub opens one HTTP request per private link stream on port 47102. Send POST with Content-Length. The request body becomes standard input.

| Route | Linux command | Result |
| --- | --- | --- |
| `/v1/linux/gzip` | `busybox gzip -c` | gzip bytes |
| `/v1/linux/lines` | `busybox wc -l` | Number of newline characters |
| `/v1/linux/sort` | `busybox sort` | Lines sorted in the C locale |

The service runs one job at a time. The input and output limits are each 65,536 bytes. A compressed result can exceed that limit. Expect 413 for excessive size, 404 for other commands, 502 for a failed process, 503 for an unavailable worker and 504 for a job that exceeds the 2.5-second wait budget. The worker checks for cancellation during the wait. Stop releases the private socket and removes the guest files. Android can terminate the service. It does not restart at boot.

## Device test

With the same environment, run `ANIMA_PROOT=1 ./gradlew :tauri-plugin-runner:connectedDebugAndroidTest` from the generated Android project on a connected ARM64 device. The Alpine test checks availability, line counting, sorting, a binary gzip round trip, output limits, rejected operations, cleanup and restart. Use the instrumentation argument `linux=required` to fail if PRoot was omitted. Use `linux=disabled` to verify a stock build rejects Linux starts.

## Catalogue installations (M6-5)

For the two optional server recipes, pass a third argument to `prepare-proot.py`. Supply a directory containing the Alpine aarch64 packages `valkey-9.0.8-r0.apk` and `caddy-2.11.9-r0.apk`. Preparation verifies both digests and stages only the server binaries. Running preparation without that directory removes these optional assets.

On the enrolled Android device, open Hosting → Catalogue → On this Android device. Review the recipe and choose Install and start. Anima checks enrollment and hub contact before launching the server. Only a successful local protocol check records an installation. Hosting → Applications lists installations for this enrollment. Stop preserves data in app-private storage excluded from Android backup. Remove requires confirmation and deletes this recipe's data. Android may stop the process. Restart from Applications.

| Program | Private HTTP requests on port 47102 | Storage |
| --- | --- | --- |
| Valkey | PUT, GET and DELETE at `/v1/store/{key}` | Up to 256 keys with 64 KiB each. The service saves a snapshot after each mutation. SQLite uses the same route with separate data. |
| Caddy | PUT or GET at `/v1/site` | One file of up to 64 KiB. A write replaces the file atomically. Reads go through Caddy and return opaque bytes. |

Only one workload runs at a time. Both servers listen on private Unix sockets. The link accepts fixed operations only. Power and thermal pauses block requests while the child stays resident. PRoot sees its own memory map for the ARM64 Valkey safety check. This build provides local installation, without remote scheduling, arbitrary Compose input, public routes or boot persistence.

Use the instrumentation argument `servers=required` to require both recipes in the deployment test. Use `servers=disabled` to check that a build without the assets rejects both deployment commands.
