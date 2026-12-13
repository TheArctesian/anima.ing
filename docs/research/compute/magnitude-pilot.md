# Magnitude on one CUDA device

The [compute plan](../../plans/compute-plan.md) owns C3-MAG. This pilot is an opt-in example of
the daemon library on Linux x64. It uses the native inference worker of Magnitude 0.3.29. It
does not register a runtime, model copy or validation with the hub. It does not start a public
model address or change the selection of llama-server.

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
cargo build -p anima-daemon --features magnitude-pilot --example magnitude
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

## Limits of the pilot

The application starts the worker as the current user. The folder and cache are supplied by
that user. This check has no daemon sandbox or remote work input. The pinned worker's
[private API](https://github.com/magnitudedev/magnitude/blob/c35c9379845c/inference/service/api/src/lib.rs)
and evaluation flags can change with the release. The pilot does not redistribute the worker.

Before use on a hub request, the open work includes the runtime list and reservation rules
in [K11](../../../contracts/compute/model-work.md), verified model files, enforcement of
device policy, isolation, and measurements of memory growth and shared disk bandwidth.
A local success does not establish that a model used the SSD during generation.
