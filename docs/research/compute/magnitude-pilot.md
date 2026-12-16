# Magnitude on one CUDA device

Anima chooses the engine on a local `model_load` by default (C3-MAG in the
[compute plan](../../plans/compute-plan.md), R-878). There is no additional switch or build
feature. The existing model work switch still applies. A local request can start a managed router (C3-SERVE).

| Tested workload on an RTX A5000 | llama.cpp | Magnitude | Default choice |
| --- | ---: | ---: | --- |
| Qwen4 35B, short prompt, weights fit across RAM and GPU | 107.83 tokens/s | 88.83 tokens/s | llama.cpp |
| Qwen3.5 122B, mixed prompts, 18 GiB host limit | 1.66 tokens/s | 6.19 tokens/s | Magnitude |
| Same host limit, short coding prompts | 10.98 tokens/s | 9.46 tokens/s | Magnitude finished sooner, 4.80 s vs 6.89 s |

These are small local samples at 4096 tokens of context, one client and warm engines. Cold startup can
take several minutes. Anima uses memory pressure as a prediction. It does not benchmark a user's prompt.

## Automatic loads

The first case for offload is an otherwise idle Linux x64 node with a CUDA llama-server router, a
private model address and one NVIDIA GPU. The daemon checks the architecture and sparse expert counts
in the GGUF metadata. It accepts one pulled model with only GGUF shards, default settings or 4096 tokens
of context, no explicit reservation and no pin. It keeps llama.cpp for other loads and as the fallback
when preparation fails, subject to normal memory checks. It never repeats a user's request on another engine.

On the first eligible load the daemon fetches the fixed 0.3.29 archive via its download child and checks
its size and SHA-256. The archive and kernel cache stay under `model-state/magnitude`. The worker runs
in a separate server cgroup with a fresh key. It must pass the listener, CUDA plan and text checks before
the model address uses it. A system requiring the signed launcher also requires the binary on its kept
list. The worker stays up for reuse. The daemon ends it on unload, idle expiry, loss of the parent server
or shutdown. A conflicting load can displace an unpinned, idle worker after the 30 second settling time.

The [load rules](../../../contracts/compute/model-work.md#111-loading-memory-and-the-pin-l1-15-fit-020-to-fit-025)
describe the allowances. They are estimates. A weight cap does not guarantee a limit on all allocations.
On a cold request the model address polls every two seconds. The hub uses the bound device and a
completed library pull. It requests a fresh inventory, a load and a fixed validation probe as needed.
Concurrent requests share pending jobs. A request for a different machine still fails locally.
An absent `model-sources.json` selects bundled, digest-pinned llama.cpp sources. An explicit
list replaces them, even if empty. The daemon prefers a permitted installed release and verifies
it on reuse. On an empty router, startup failure can trigger another eligible release. Keep
existing sources and the previous verified runtime until the replacement passes validation.

The desktop chat requests `Anima-Wait: 900` to allow time for an initial compilation.
For external clients the default wait is 120 seconds. Use the same header for a cold start.
A timeout ends the request. Cancellation releases that caller's wait. The last waiter can stop
a matching automatic load. Shared work and pins survive a single caller leaving.
`Anima-Wait: 0` returns immediately when there is no ready route. The `Anima-Engine` response header
identifies the locally verified engine. The daemon records the selection, startup time and estimated
memory by tier. The usage record includes the time spent waiting. These estimates do not measure
SSD bandwidth or guarantee a particular GPU split. The daemon keeps its last 64 managed startup observations in memory. On the same copy it ranks
recently failed releases last for five minutes and can compare startup times of successful releases.
A restart clears that history. On a qualifying spill the controller compares local synthetic
timings and at most one peer. It accounts for startup before switching. The Hub separately
uses completed requests to calibrate the estimate shown before download. Actual prompts are
never replayed for benchmarking.

## Run a check

Use a trusted local folder with one supported GGUF model. Keep all its shards together.
Use an empty private folder for the first cache. Use that same cache for later runs on the
same machine. The cache holds measurements and compiled kernels from Magnitude and CUDA. The first
measurement and kernel compilation can take several minutes.

1. Get the file [magnitude-icn-base-linux-x64-gnu.tar.gz](https://github.com/magnitudedev/magnitude/releases/download/%40magnitudedev/cli%400.3.29/magnitude-icn-base-linux-x64-gnu.tar.gz)
   from the Magnitude release. Keep the archive intact. The pilot checks a private copy against
   the pinned SHA-256 before it extracts or starts anything. No installer or Desktop is needed.
2. Set `ARCHIVE` to the path of the archive and `MODEL_FOLDER` to the folder of the model.
3. Run the example from the root of the repository. The numbers below are example budgets for
   a 24 GiB card. Check the memory available on the machine first.

```sh
cache=$(mktemp -d)
cargo build -p anima-daemon --example magnitude
target/debug/examples/magnitude "$ARCHIVE" "$MODEL_FOLDER" "$cache" 30 21 1024
```

The three numbers give the weight cap across memory tiers in GiB, the GPU budget in GiB,
and the allowance for context growth in MiB. The example checks the startup estimate plus
this allowance against the GPU budget. It uses a context of 4096 tokens and plain decoding.
The preview excludes future context growth. The allowance is a planning input. It does not
enforce a hard memory limit. To constrain system RAM and file cache, run the built executable
in a separate cgroup, for example with
`systemd-run --user --scope -p MemoryMax=18G -p MemorySwapMax=0` before the executable.

The example starts one private worker. It checks the process, API version, build, loopback
listener and load plan. It waits for the requested instance, checks its device and context,
and sends Anima's fixed text probe. A successful run prints a JSON object with
`"probe":"passed"` and `"stopped":true` after the worker exits.
The field `workerExit` reports `graceful` for a normal shutdown. If the worker does not
exit in one minute, the pilot closes the parent pipe. The worker watchdog then stops its
process group. The pilot reports `watchdog` only when it observes the expected exit and
the group is empty. The deadline for startup, load and both text requests is 20 minutes.
Shutdown has a separate deadline.

For one additional request, pass `--stdin` and send up to 8192 bytes of UTF-8 text.
The answer goes to standard output in the JSON field `answer`. The worker gets the request
only after the probe passes. This mode has no conversation history and no tool execution.

```sh
printf '%s' 'What is seven plus four? Answer with a number.' |
  target/debug/examples/magnitude "$ARCHIVE" "$MODEL_FOLDER" "$cache" 30 21 1024 --stdin
```

## Limits of the standalone check

The application starts the worker as the current user. The folder and cache are supplied by
that user. This check has no daemon sandbox or remote work input. The pinned worker's
[private API](https://github.com/magnitudedev/magnitude/blob/c35c9379845c/inference/service/api/src/lib.rs)
and evaluation flags can change with the release. The pilot does not redistribute the worker.

A local success does not establish that a model used the SSD during generation. Test the managed
path separately with the [human check](../../need-human-testing.md).

## Reproduce the managed worker check

Build the daemon with `cargo build -p anima-daemon --bin anima-daemon`. Prepare a fresh private
directory for this test. Under it, create `models/copies/0192f6aa-0000-7000-8000-000000000002`
with an ordinary copy of the GGUF files. The check uses an 8 GiB host planning budget, a
fixture router identity and the real daemon launcher. The Qwen4 35B UD-Q3_K_XL split files
on a 24 GiB A5000 exceed that planning budget plus the GPU allowance. The two tests below
need a user scope on a Linux system with cgroup v2. Run from the repository root.

```sh
export ANIMA_TEST_DAEMON="$PWD/target/debug/anima-daemon"
export ANIMA_TEST_MAGNITUDE_HOME="$fixture"
systemd-run --user --scope -p Delegate=yes -p MemoryMax=18G -p MemorySwapMax=0 \
  cargo test -p anima-daemon --lib smoke_live_offload -- --ignored
systemd-run --user --scope -p Delegate=yes \
  cargo test -p anima-cli --lib authenticated_local_request_streams -- --ignored
```

The first test loads twice, checks publication and unloads. On 2026-12-13, the managed test
passed on the A5000 in 281 seconds with an 18 GiB cgroup limit, no swap and the 8 GiB planning
budget. The archive was already cached. The GPU returned to its pre-test memory level after
unload. This is a lifecycle check. It does not measure physical SSD reads.

The second uses a scripted hub and
worker and checks the caller key, peer ownership, local model name and streaming response.
