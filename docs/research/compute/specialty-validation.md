# Specialty runner validation on 16 December 2026

[C3-AUTO](../../plans/compute-plan.md) tested two Qwen3.6 35B A3B
checkpoints for [HT-441](../../need-human-testing.md#ht-441--additional-local-runners-c3-runners).
**Keep both runners out of automatic selection.** Each configuration
missed the exact answer on `long-route`, a choice under a budget. Each
row covers one worker start and eight warm requests. The quantizations
differ from the [GGUF comparison](gguf-validation.md).

| Engine and expert placement | First answer from launch | Warm tokens/s | Warm first text | Warm total | Peak GPU | Peak host charge | Answers | Tool calls |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| NInfer device | 20.52 s | 207.49 | 130 ms | 0.685 s | 21,572 MiB | 790 MiB | 6/7 | 3/3 |
| NInfer host with 7 GiB expert cache | 27.65 s | 111.05 | 885 ms | 1.985 s | 12,284 MiB | 19,415 MiB | 6/7 | 3/3 |
| ExLlamaV3 with EXL3 | 87.34 s | 137.52 | 358 ms | 1.286 s | 18,212 MiB | 3,743 MiB | 6/7 | 0/3 |

NInfer 2026-12-16.3 logged draft proposals in both two-draft runs.
Device mode peaked only 92 MiB below its 21,664 MiB stop threshold.
Host mode increased free VRAM after the first answer from 1,170 to
10,414 MiB and added 1.30 s to median warm latency. The host and
EXL3 thresholds were 21,400 MiB. ExLlamaV3 1.7.4 with Torch 2.10.0 and
CUDA 12.8 rejected tools as expected for its text adapter. Its slowest
warm request took 4.49 s to first text and 5.39 s in total.

## Protocol

A temporary driver used the [pinned inputs and supervisor](runner-pilot.md)
on Pop!_OS with an RTX A5000, 24 GiB VRAM, NVIDIA driver 595.104.02,
an i9-9940X and 93 GiB RAM. The NInfer mixed-precision checkpoint at
`f52a5a99` and EXL3 at `d63c90b9` (4.08 in the quantization config) have
separate [manifests](../../../quality/src/bench/runners/artifacts/checkpoints.ts).
Preflight rejected mismatched file layouts before launch.

Each authenticated loopback worker ran alone in a fresh user systemd
scope with 48 GiB host memory including charged file cache and zero swap.
Shared file pages can be charged outside that scope. Host figures alone
cannot size a deployment. The pilot checked GPU memory about every 400 ms
and required 1,024 MiB of free headroom at admission. Peaks are samples.
The first answer includes startup and compilation after file verification.
The OS file cache was uncontrolled.

A single client used a 4,096-token context and greedy decoding with
thinking disabled. A long initial request preceded eight alternating short
and long [scenarios](../../../quality/src/bench/runners/run.ts), all with
128 output tokens. The table shows warm medians. Throughput uses native
decode timings when token counts match or a stream estimate otherwise.

The [reference cases](../../../quality/src/bench/runners/validation/answers.ts)
checked four short and three long exact answers plus two structured dispatch
calls. The [pilot](../../../quality/src/bench/runners/probe.ts) checked a
streamed tool call. All workers passed arithmetic and overlapping request
checks, which allow queueing.

## Cancellation

All workers recovered after a disconnect at first text. Separately, we
aborted each unfinished counting stream after 3.1 seconds with a 2,048-token
cap. We sampled each worker’s streaming multiprocessor (SM) utilization
with `nvidia-smi pmon` about once per second. All workers answered a
follow-up correctly.

| Worker | Worker SM at 2 s | Time from abort to first SM dash | Card usage in final four samples |
| --- | ---: | ---: | ---: |
| NInfer device | 99% | 1.0 s | 11–15% |
| NInfer host | 97% | 2.0 s | 13–15% |
| ExLlamaV3 | 96% | 2.0 s | 12–16% |

The process counters are consistent with GPU work stopping. A dash means
no numeric activity reading. Polling cannot establish the exact stop time.
Card counters include desktop activity. After shutdown each worker PID
and listener disappeared and each scope was empty. These private endpoints
did not exercise normal Anima chat. We rechecked both checkpoints against
the pinned SHA-256 manifests after shutdown and removed the temporary
weights, runtimes and environment.

## Distribution review

The [NInfer source](https://github.com/iamwavecut/ninfer-all/blob/7c4ef41847d059f9ca0f741406177349ae261803/LICENSE)
and both checkpoint cards ([NInfer](https://huggingface.co/neroued/Qwen3.6-35B-A3B-NInfer),
[EXL3](https://huggingface.co/yeasah/Qwen3.6-35B-A3B-exl3)) identify Apache 2.0.
[Section 4](https://www.apache.org/licenses/LICENSE-2.0) covers license copies,
change notices, attribution and applicable NOTICE files. [ExLlamaV3](https://github.com/turboderp-org/exllamav3/blob/v1.7.4/LICENSE)
uses MIT, which requires preserving its copyright and permission notice.

The [NInfer release](https://github.com/iamwavecut/ninfer-all/releases/tag/2026-12-16.3)
links dav1d, Mbed TLS and [FFmpeg](https://ffmpeg.org/legal.html).
Review the shipped notices, sources and LGPL relinking requirements before packaging.
Check [PyTorch](https://github.com/pytorch/pytorch/blob/v2.10.0/LICENSE), the other
Python dependencies and NVIDIA's distribution terms for
[CUDA 12.8](https://docs.nvidia.com/cuda/archive/12.8.1/eula/index.html) and
[CUDA 12.9](https://docs.nvidia.com/cuda/archive/12.9.1/eula/index.html)
for the exact libraries shipped. These tests used private local installations.
They do not grant redistribution approval.
