# Additional local runners on one CUDA device

[C3-RUNNERS](../../plans/compute-plan.md) is a research pilot for the Qwen3.6 35B A3B family.
The commands read trusted local inputs. They do not install a runtime, replace a model,
change the compute policy or send traffic through the user's model address.
For serving, see [the automatic planner](model-pool.md) and
[the device comparison](#automatic-selection) below.

Uses RustingStrata by Vasyl Trefilov. The [upstream license](https://github.com/RustingStudio/RustingStrata/blob/v1.8.5/LICENSE.md)
and attribution apply to the upstream worker. No worker binary is in this repository.
Review the terms of each runtime, dependency and model before distribution.

## Prepare the machine

Use Linux x86-64 with one Ampere or Ada NVIDIA card, a driver for the chosen CUDA build,
`nvidia-smi`, cgroup v2, a user systemd session, Bun and an idle machine. Use a private
folder on local storage for inputs and reports. Use normal files. Do not use links to
model caches. Do not copy files into a running installation. The example variables
below name absolute paths in the private folder. Use the artifact that matches the
requested runner. A benchmark of another quantization does not establish answer quality
or speed for an installed copy.

- For both GGUF engines, set `GGUF` to `Qwen3.6-35B-A3B-UD-Q4_K_XL.gguf` from
  [Unsloth revision 5bc3e238](https://huggingface.co/unsloth/Qwen3.6-35B-A3B-MTP-GGUF/tree/5bc3e238d916f48a861bac2f8a1990a0e9b7e98d).
  This single file includes the MTP head. The check covers all 22,853,663,008 bytes.
- Set `RUSTING` to the executable `rustingstrata-linux-x86_64` from
  [RustingStudio v1.8.5](https://github.com/RustingStudio/RustingStrata/releases/tag/v1.8.5).
  Set `NVRTC` to `nvidia/cuda_nvrtc/lib/libnvrtc.so.12` from
  `nvidia-cuda-nvrtc-cu12==12.8.93`. Keep the matching `libnvrtc-builtins.so.12.8` beside it.
  The pilot checks the digest of each file. Two speculative tokens are the default here.
- Set `LLAMA` to the executable `llama-server` in a verified
  [llama.cpp b13146](https://github.com/ggml-org/llama.cpp/releases/tag/b13146) CUDA 12.8
  bundle. To reproduce the Anima bundle, unpack both Linux x64 CUDA archives in separate
  folders. Copy the files in `llama-b13146` into an empty directory with `cp -L`.
  Copy `libcudart.so.12`, `libcublas.so.12` and `libcublasLt.so.12` from the cudart archive
  into that directory. The pilot checks the combined digest from the Anima release catalog.
- For [NInfer-all 2026-12-16.3](https://github.com/iamwavecut/ninfer-all/releases/tag/2026-12-16.3),
  use the unmodified Linux CUDA 12.9 sm60 through sm89 bundle at 7c4ef41.
  Set `NINFER` to its `ninfer-serve`. Set `NINFER_MODEL` to a directory with
  `artifact-manifest.json` and `qwen3_6_35b_a3b.ninfer` from
  [neroued revision f52a5a99](https://huggingface.co/neroued/Qwen3.6-35B-A3B-NInfer/tree/f52a5a9984e29879c4af39b096325f93a1aff8d3).
  The host option caps the expert cache at 7,168 MiB. Omit it for device mode.
- For [ExLlamaV3 1.7.4](https://github.com/turboderp-org/exllamav3/releases/tag/v1.7.4),
  set `EXL_PYTHON` to the `bin/python` of a trusted virtual environment created with
  `/usr/bin/python3.12 -m venv`. Use the upstream CPython 3.12 Linux x64 wheel for
  CUDA 12.8 and Torch 2.10.0, `torch==2.10.0+cu128` and `tokenizers==0.22.2`.
  Triton needs a C compiler and the matching Python 3.12 development headers.
  Provide them on the host or copy the contents of the distribution package's
  `usr/include` tree into the virtual environment's `include` directory.
  The adapter checks the ExLlamaV3 package and native extension. Other dependencies
  are part of the trusted environment. Set `EXL_MODEL` to all checkpoint and tokenizer
  files at [yeasah revision d63c90b9](https://huggingface.co/yeasah/Qwen3.6-35B-A3B-exl3/tree/d63c90b9cf3c3d6a2eac7d61781a6082a0bfdc66).
  This small adapter supports one text message. It rejects tool calls.

## Run a trial

Run one command at a time from the repository root. Choose the same limits for each
comparison. These examples use a 48 GiB host ceiling and a 21,100 MiB device budget.
Change them for the machine. The scope limits host memory including charged file cache,
with swap disabled for this worker. GPU memory is sampled for the processes of the
scope. This is a stop condition, not a hard GPU quota. Short peaks can escape sampling.
The pilot reserves at least 1,024 MiB of free GPU memory at admission. It stops above
the device budget or below 512 MiB free. Check headroom before a run.

```sh
run=quality/src/bench/runners/run.ts
bun "$run" --engine llama.cpp --executable "$LLAMA" --model "$GGUF" --gpu-mib 21100 --out local.json
bun "$run" --engine rustingstrata --executable "$RUSTING" --nvrtc "$NVRTC" --model "$GGUF" --gpu-mib 21100 --out draft.json
bun "$run" --engine ninfer --executable "$NINFER" --model "$NINFER_MODEL" --host --gpu-mib 21100 --out host.json
bun "$run" --engine exl3 --executable "$EXL_PYTHON" --model "$EXL_MODEL" --gpu-mib 21100 --out exl.json
bun quality/src/bench/runners/score.ts 10 local.json draft.json
```

Use `--drafts 0` to measure the same RustingStrata or NInfer artifact without MTP.
Use `--warm 8 --tokens 128` for the default eight warm requests. Use `--sessions 3`
for three worker starts with separate cache directories. This writes numbered files
such as `draft.json.1.json`. To test the cost of compilation, add `--reuse-kernels`
to both GGUF commands with `--sessions 4`. Only the compiled kernel directory
survives a worker restart inside that run. The first report uses the fresh profile.
Compare files 2 through 4 separately. Their profile records permission to reuse
kernels. The pilot cannot guarantee a cache hit. The temporary cache is removed
at the end. For comparison, alternate the engines between trials.
Delete only temporary inputs and test environments after the trial.

The time of a cold request starts at process launch after artifact verification.
It includes compilation and a full first generation. The OS file cache can be warm.
The pilot checks the listening socket, authenticated API and real streamed text.
It records the first visible text, total time and decode rate for fixed prompts,
then checks arithmetic, a tool call, stream interruption with recovery, and two
overlapping requests. A successful client interruption cannot prove that GPU work
stopped immediately. The report contains no request or response text.

The score command takes a request count followed by report paths. It uses one
cold request plus the remaining warm requests. It checks for identical artifacts,
device, workload, limits and output lengths. A recommendation also requires
three distinct cold trials and at least 20 warm observations, a gain above 10%,
and a warm p95 first-text regression of at most 10%. Review the individual checks.
The rank is evidence for a pilot. It cannot approve automatic routing, prove
independent cold starts or establish answer quality. Repeat [HT-441](../../need-human-testing.md)
before a rollout.

## Measurements on 2026-12-16

Keep llama.cpp as the default for this GGUF. With compiled kernels available,
RustingStrata decoded 53% faster and reduced estimated time for ten requests by
12.5%. Its warm p95 time to first text increased by 36%. This exceeded the 10%
limit. A fresh kernel cache also made the first answer take minutes.

These are process restarts on the same RTX A5000 (24 GiB, driver 595.104.02),
Core i9-9940X and 93 GiB of RAM on Linux. Each row covers three starts and
24 timed warm answers. The limits were 21,100 MiB of GPU memory and 48 GiB
of host memory per scope. Each engine received one request at a time, a 4,096
token context, temperature zero, thinking disabled and 128 output tokens.
The harness alternated short and long prompts. It ran the restart series in
blocks by engine. The two GGUF engines read the same file. The pilot observed
draft proposals in each RustingStrata run.

| Engine on restarts | First answer from launch | Warm tokens/s | Warm first text | Warm p95 first text | Warm total | Projected ten requests |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| llama.cpp b13146 | 9.65 s | 108.52 | 227 ms | 343 ms | 1.402 s | 22.27 s |
| RustingStrata 1.8.5 with two drafts | 9.43 s | 166.43 | 366 ms | 466 ms | 1.117 s | 19.49 s |

Timings are medians unless marked p95. The projection adds nine median warm
totals to the first answer from launch. Decode uses native timing when the
stream reports matching token counts and duration. Otherwise it estimates the
rate from the stream. First text and total time are measured at the client.

With fresh kernel directories the two first answers took 242 and 284 seconds
on RustingStrata and 9.88 and 30.49 seconds on llama.cpp. These two starts per
engine fall below the ranking minimum. File cache state was uncontrolled and
some early runs overlapped background downloads. The harness checks digests
on every start, outside the timings. Interrupting a real GGUF read stopped
the command in 35 ms and left the private scratch directory empty.

Observed GPU peaks were 20,734 MiB for RustingStrata and 20,738 MiB for
llama.cpp. Their maximum host charges were 23,910 and 7,583 MiB respectively.
A shared file page may be charged outside the scope. Do not use those host
measurements as a sizing rule.

### Other artifacts

These are separate observations of one start and eight warm requests per
artifact. The checkpoint formats and quantizations differ. Neither can win
the GGUF comparison or authorize a model replacement.

| Engine | First answer from launch | Warm tokens/s | Warm first text | Warm total | Peak GPU | Peak host charge |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NInfer-all with host experts, 7 GiB expert cache and two drafts | 24.30 s | 113.17 | 879 ms | 1.950 s | 12,282 MiB | 19,381 MiB |
| ExLlamaV3 with EXL3 | 76.53 s | 142.30 | 332 ms | 1.231 s | 18,208 MiB | 3,282 MiB |

All four runners passed basic arithmetic, interruption and recovery, and two
overlapping client requests. The servers could queue those requests. This
check does not demonstrate parallel decoding. Both GGUF engines and NInfer
passed the tool case. NInfer also showed draft proposals. ExLlamaV3's text
adapter rejected tools. Its initial generation failed during compilation
despite a ready API. Supplying the Python headers inside the temporary
environment fixed the failure. Only complete trials are in the data.

Repeat in alternating order, check unconstrained NInfer device mode on a
card with enough headroom, and review answer quality, GPU cancellation and
licensing before considering any routing change. These observations apply
only to this machine, the listed inputs and the measured request lengths.

### Replay without weights

The [trial reports](runner-2026-12-16.json) use a shared study label in place
of the machine fingerprint. To reproduce the ten-request comparison, run

```sh
bun -e '
import {score} from "./quality/src/bench/runners/score.ts"
import reports from "./docs/research/compute/runner-2026-12-16.json"
console.log(JSON.stringify(score(10, reports.ggufRepeat), null, 2))
'
```

Use `ggufFresh`, `ninferHost` and `exl3` separately to inspect the other trials.


## Automatic selection

C3-AUTO uses the [model work contract](../../../contracts/compute/model-work.md)
for managed demand loads. It uses the local measurements for one copy only.
The [GGUF validation](gguf-validation.md) and [other formats](specialty-validation.md)
are examples from a single machine. Their timings do not set defaults.

The first comparison targets the managed b13146 CUDA router on Linux x86-64
with one NVIDIA GPU of compute capability 8.0, 8.6 or 8.9. It reads the GGUF
architecture, checks every named shard and budgets the sum of their sizes
plus 4 GiB of host memory. It requires an admitted local placement and at least
8 GiB in the GPU budget. The [supported Qwen families](https://github.com/RustingStudio/RustingStrata/blob/v1.8.5/docs/MODELS.md)
considered here are `qwen3`, `qwen3moe`, `qwen3next`, `qwen35`,
`qwen35moe` and `qwen4exp`. The last three use two drafts only with a
matching next-token head. Other machines, models and explicit settings
keep their existing serving paths. Never replace the user's weights with
a different quantization to obtain a faster score.

A thermal slowdown signal before, during or after a trial discards the
comparison. No power, clock or fan settings change.

The node checks the upstream executable and license and the unmodified
[NVRTC wheel](https://pypi.org/project/nvidia-cuda-nvrtc-cu12/12.8.93/)
against fixed sizes and hashes. Keep the [CUDA terms](https://docs.nvidia.com/cuda/archive/12.8.1/eula/index.html)
with the NVIDIA distribution. Hosts requiring a signed launch list must
receive that list through the normal release process. A missing approval
leaves the existing router in service.

Check the candidate on [seven exact references](../../../quality/src/bench/runners/validation/answers.ts)
including two overlapping requests. A wrong answer keeps the baseline
for 14 days, even when both engines make the same mistake. A transient
failure starts a ten-minute cooldown. Tests also require a correct tool
call, simple generation and retrieval, and a fresh Hub validation upon
an engine change.

After an idle preparation start to compile GPU kernels, alternate the
order of the two engines across three pairs of starts. Charge a fresh
load to each comparison and check eight responses of 128 tokens per
start. The median winning start must beat even the quickest baseline
start, and its slowest start must beat the median baseline, counting
one median request in each total. Apply the service and first-text
thresholds in the contract as well. A warm decode rate alone cannot win.
Only the local daemon keeps the last 32 comparison records, with numeric
durations, a timestamp and an opaque identity. No user prompt is needed.

### Anima launcher check on 16 December 2026

On the A5000 from the [matched trials](gguf-validation.md), Anima's fetch
child retrieved the pinned license, executable and NVRTC wheel into a
disposable directory. All three digests matched. The ignored
`model::load::runners::live::contained_cuda_runner` test used a separate
user service with delegation, a 48 GiB memory cap and zero swap. It used
the same read-only GGUF and a copy of the compiled kernel cache. Its parent
router identity was a fixture. It did not publish a model address.

The first launch stopped at the pressure guard. The monitor did not
distinguish a missing sample from a budget overrun in that run. The second
launch used the same limits. It reached validated generation after 21.94 s
in a debug build, passed authentication, tool and retrieval checks, showed
actual draft proposals and completed eight 128-token streams. It failed
the separate reference suite. The worker and listener stopped. This checks
the worker path and the refusal to qualify. A successful promotion through
the installed client and Hub still needs [HT-441](../../need-human-testing.md#ht-441--additional-local-runners-c3-runners).
