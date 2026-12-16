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

Alpine mode runs up to six jobs concurrently through the shared Android request pool. Each request launches its own PRoot process. Jobs share the packaged BusyBox executable and loader. Each job gets a separate working directory, temporary files and streams. The runner removes that directory when the job finishes, including after errors and cancellation. Stop drains the handlers before removing the shared files. This separation prevents file collisions. All processes still share the Android app UID.

The service declines excess requests with HTTP 503 instead of queuing them. The input and output limits are each 65,536 bytes. A compressed result can exceed that limit. Expect 413 for excessive size, 404 for other commands, 502 for a failed process, 503 for an unavailable worker and 504 for a job that exceeds the 2.5-second wait budget. The worker checks for cancellation during the wait. Stop releases the private socket and removes the guest files. Android can terminate the service. It does not restart at boot.

## Device test

With the same environment, run `ANIMA_PROOT=1 ./gradlew :tauri-plugin-runner:connectedDebugAndroidTest` from the generated Android project on a connected ARM64 device. The Alpine tests check concurrent batches of mixed operations, isolation of an oversized result, availability, line counting, sorting, a binary gzip round trip, output limits, rejected operations, cleanup and restart. Use the instrumentation argument `linux=required` to fail if PRoot was omitted. Use `linux=disabled` to verify a stock build rejects Linux starts.

## Catalogue installations (M6-5)

For the two optional server recipes, pass a third argument to `prepare-proot.py`. Supply a directory containing the Alpine aarch64 packages `valkey-9.0.8-r0.apk` and `caddy-2.11.9-r0.apk`. Preparation verifies both digests and stages only the server binaries. Running preparation without that directory removes these optional assets.

On the enrolled Android device, open Hosting → Catalogue → On this Android device. Review the recipe and choose Install and start. Anima checks enrollment and hub contact before launching the server. Only a successful local protocol check records an installation. Hosting → Applications lists installations for this enrollment. Stop preserves data in app-private storage excluded from Android backup. Remove requires confirmation and deletes this recipe's data. Android may stop the process. Restart from Applications.

| Program | Private HTTP requests on port 47102 | Storage |
| --- | --- | --- |
| Valkey | PUT, GET and DELETE at `/v1/store/{key}` | Up to 256 keys with 64 KiB each. The service saves a snapshot after each mutation. SQLite uses the same route with separate data. |
| Caddy | PUT or GET at `/v1/site` | One file of up to 64 KiB. A write replaces the file atomically. Reads go through Caddy and return opaque bytes. |

Start Valkey and Caddy together from Catalogue or Applications. Each recipe has one process, a separate temporary root and a private Unix socket. Stop a row to stop just that application. Settings and the notification stop the whole session. Stop all services before removing an installation.

The Android service accepts up to six simultaneous connections across control and data, with one request per connection. At capacity it closes excess connections without queuing. The data bridge returns HTTP 503. For an uncertain control result, refresh status before deciding whether to retry.

Reads can overlap. Writes lock only the target service, protecting the key limit, Valkey saves and Caddy file replacement. Deployment commands run one at a time. A stop waits for the target's in-flight operations before closing it. Session shutdown interrupts unfinished client transfers and drains handlers before releasing the database or processes.

To run all three together, choose Settings → Runner capabilities → Start Alpine Linux jobs on the phone. Start Valkey and Caddy locally or enable Remote deployments and deploy them from the hub. You can also enable Alpine after the servers start. With Remote deployments enabled, the paired hub operator can also start or stop Alpine jobs. Starting remote control alone leaves the current Alpine state unchanged.

All three share the six connection slots, enrollment lifetime and power limits. Use Stop Alpine jobs to withdraw just the job routes and remove their temporary files. Stopping an individual server leaves the other workloads active. The notification stops the entire session. SQLite and SHA-256 still use separate, exclusive modes. SQLite shares the store route with Valkey. The link accepts fixed operations only. Power and thermal pauses block requests while the servers stay resident. PRoot sees its own memory map for the ARM64 Valkey safety check. These recipes do not accept arbitrary Compose input, public routes or boot persistence.

Use the instrumentation argument `servers=required` to require both recipes in the deployment test. Use `servers=disabled` to check that a build without the assets rejects both deployment commands.

## Remote deployments (M6-6)

Use the optional PRoot build on the phone. Alpine works without either optional server asset. Update the hub, its link helper and the client together. Enroll the phone on that hub and choose Settings → Runner capabilities → Start Remote deployments. This foreground mode is separate from local control and requires a fresh acknowledgment from the enrolled hub. The Android notification's Stop action ends remote control and stops all running services. To delete data, stop remote control and remove the installation locally.

From another signed-in client open Hosting → Catalogue → Paired Android devices. Choose the phone by its link fingerprint and refresh its status. The picker lists link peers, including machines without an Android runtime. Only a responding Android node can offer recipes. Review the install, confirm the device and choose Install and start. Hosting → Applications lists each enrolled Android machine with its installed services. Start and stop them there or on its machine page. Machines counts installed services. Applications counts running services separately. Valkey and Caddy can run together. The optional `running` list reports all active recipes. Its absence indicates a single-service runner. The legacy `active` field reports the first running recipe or an empty string. A refresh reads the paired link again. If the phone cannot confirm its state, check Remote deployments on the phone and refresh before acting.

For browser enrollment on the self-hosted link hub, serve the client with ANIMA_WEB_ROOT and explicitly set ANIMA_PUBLIC_ORIGIN to the exact loopback listener, including its scheme and port. For example, use `http://127.0.0.1:8080` for ANIMA_LISTEN `127.0.0.1:8080` without TLS. Use the browser on that computer. Sign in with the operator password and TOTP, then create the invite in Settings → Devices on the link. The phone uses its existing invite and sign-in flow. Hosted gateway settings are unnecessary.

Inventory matches the enrolled Android reporter's link address to a single paired key. Enable the reporter during enrollment. Names alone cannot establish the match. Docker operations remain separate.

The Android app reports its process CPU time as a share of available processor capacity. It needs two samples to show a reading. On Android the CPU series covers the Anima process only. It excludes other apps and separate PRoot processes. The Devices and Machines meters label this App CPU. With no configured checks, a fresh authenticated Android report makes the device Up. Reports run while the app is visible. The hub marks a silent reporter stale after 30 seconds at the next sweep, which returns the device to Unknown. Maintenance and configured checks keep priority.

While the hub tab is visible, Applications and machine detail refresh confirmed Android rows every five seconds. Catalogue checks the selected device after the first successful status read while the paired-device panel is open and no installation review is in progress. If the phone stops responding, the hub hides the controls until you refresh. The All filter counts the Alpine control row, while installed application totals include only the installed servers.

When a start or stop receipt is missing or contradicts the request, Applications reads status once. It does not repeat the command. Check the displayed service and the audit log before retrying.

For Alpine, choose Start Alpine jobs under the selected device in Catalogue, or Start on the Alpine jobs row in Applications or machine detail. Enabled means the worker accepts gzip, line count and sort requests on the existing private port. It does not mean a job is currently executing. Starting the worker requires no application installation. It does not change the installed application count. Older runners omit the Alpine controls.

Stop Alpine jobs cancels active jobs and disables the three job routes without stopping Valkey or Caddy. While Remote deployments remains enabled, an operator can start Alpine again. To withdraw this permission on the phone, stop the entire remote session. GraphQL returns `alpineEnabled` separately from the server lists. A null value means the runner or link helper does not advertise support. Job input and output stay on the data link.

The same operations are available to a signed-in operator through the CLI. Use the public key from `anima link devices --json`.

```sh
anima link android "$key" status
anima link android "$key" start-alpine
anima link android "$key" stop-alpine
anima link android "$key" deploy-valkey
anima link android "$key" stop-valkey
anima link android "$key" start-valkey
```

Caddy uses the same actions with `caddy` in place of `valkey`. Commands are synchronous and never queued. If the link drops before the receipt arrives, refresh status before deciding what to do. A duplicate install, starting an uninstalled recipe and stopping the wrong application all fail without replacing the active service. The phone checks availability and power constraints before starting. Local shutdown, credential expiry and Android process termination end the session.

The operator-only GraphQL field `androidApplications` uses the owner-only link control verb `android.apps`. The hub identifies the device by its permitted public key. The phone accepts management frames only in remote mode over private link port 47103. The ordinary dial socket refuses this port. Data requests use the separate HTTP path on 47102. No command arguments, downloads, remote removal, public routes or TCP listeners are enabled. Successful changes through GraphQL write a link audit entry with the name, fingerprint and action. Direct use of the owner socket bypasses GraphQL auditing.

## Submit an Alpine job from the hub (M6-6)

Enable Remote deployments on the phone and start Alpine. In Applications or the machine's application list, open **Submit a job and view history**. Select steps in execution order. Press a numbered step to remove it. Enter standard input and choose **Submit job**. For example, enter three lines containing Zoo, ant and ANT. The default lower → sort → unique pipeline returns ant and zoo. Each completed step replaces the output preview. Cancel job requests cancellation. Wait for the cancelled receipt before assuming execution has stopped.

The same operator can use the CLI with an enrolled device key.

```sh
printf 'Zoo\nant\nANT\n' > sample.txt
anima link android "$key" submit-job --steps lower,sort,unique --input sample.txt
anima link android "$key" jobs
anima link android "$key" cancel-job --job-id "$id"
```

The phone runs one to sixteen packaged BusyBox steps. The available steps are lower, upper, sort, reverse (descending sort), unique, counts, lines, words, bytes, sha256, base64 and gzip. Unique and counts operate on adjacent equal lines. The first input is UTF-8. Each result becomes the next step's binary input. GraphQL and CLI output is base64, including for gzip. The browser displays UTF-8 when possible. The worker accepts at most 4,096 bytes of input and 4,096 bytes per result, two simultaneous pipelines, six total Alpine processes, 2.5 seconds per step and 15 seconds per pipeline. This is a process and time budget, with no separate memory sandbox.

The operator-only androidApplications mutation accepts submit-job with a fresh canonical UUID, steps and input in job. Use jobs without job to read history. Use cancel-job with the receipt ID, empty steps and empty input. The phone rejects duplicate IDs still in history. After a lost reply, check history before submitting again. History holds the latest eight receipts in memory, retaining running jobs. Stopping Alpine clears them. Operators sharing this device can see its results. Do not submit secrets. The audit records the action and target without input or results. The operator restriction excludes automation keys and MCP.

This interface runs pipelines of packaged commands. PRoot shares the app UID, so it does not accept shell scripts, executables, guest paths or arbitrary command-line flags.
