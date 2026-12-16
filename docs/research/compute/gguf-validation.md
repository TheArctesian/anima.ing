# One-device GGUF validation

This [C3-AUTO](../../plans/compute-plan.md) check contributes measurements to
[HT-441](../../need-human-testing.md#ht-441--additional-local-runners-c3-runners).
It exercises private runner processes with synthetic requests. The operator
reviews the results before closing the hardware check.

## Workload and controls

Use the [pinned runner inputs](runner-pilot.md#prepare-the-machine).
Uses RustingStrata by Vasyl Trefilov under the
[upstream license](https://github.com/RustingStudio/RustingStrata/blob/v1.8.5/LICENSE.md).
Both engines receive the same 22,853,663,008-byte Unsloth Qwen3.6-35B-A3B
UD-Q4_K_XL GGUF at revision `5bc3e238d916f48a861bac2f8a1990a0e9b7e98d`.
Its SHA-256 is `55983c5a75a1ab969824077b3bb3de4146e82a9234072b48ad4e8f92ad3fe9f1`.
The GGUF v3 header records `general.architecture=qwen35moe`,
`qwen35moe.block_count=41` and `qwen35moe.nextn_predict_layers=1`.
Block 40 includes the next-token prediction tensors. The presence of this
head establishes capability only. Successful speculative decoding requires
evidence of actual proposals.

The benchmark uses a 4,096-token context, greedy sampling, thinking disabled,
a single sequential client and a 128-token output cap for performance trials.
Each worker receives the fixed first request, then eight alternating short and
long requests from [scenario](../../../quality/src/bench/runners/run.ts).
First text excludes empty role or reasoning events. Total time covers each
request through the completed stream. Time from launch includes the first
generation. Reported rates use native decode timing when token counts match,
with a streamed time estimate otherwise. See the
[probe](../../../quality/src/bench/runners/probe/stream.ts) for validation.

For correctness, run the standard [qualification](../../../quality/src/bench/runners/probe.ts)
and the [independent cases](../../../quality/src/bench/runners/validation/answers.ts)
after timed requests. Call `review(endpoint, signal)` inside the same
supervised session. The seven text cases compare the entire trimmed answer
with a fixed reference. They cover arithmetic, time, case conversion, sorting,
long-context retrieval, stock accounting and a route choice under a budget.
Two more cases check a single structured dispatch call. The function name,
typed argument values and exact argument set must match. No function runs.
The tests retain case labels and outcomes only. They do not establish broad
model quality or application-specific suitability.

## Device protocol

For the December 16 run the NVIDIA RTX A5000 had 24 GiB of VRAM. Each
worker used a fresh user systemd scope with 49,152 MiB of host memory and
zero swap. The GPU stop threshold was 21,100 MiB, with at least 1,024 MiB
of free headroom required at admission. The [memory monitor](../../../quality/src/bench/runners/memory.ts)
samples CUDA processes belonging to the worker scope. Peaks between samples
can escape detection. The device threshold does not impose a hard quota.

This comparison measures launches with resident model files. A private
`tmpfs` directory held the read-only GGUF to avoid shared SSD contention.
Its 21.3 GiB allocation was outside the worker's scope. Host peaks in the
table therefore exclude the weight file and cannot size a deployment alone.
No system-wide memory or cache setting changed.

A temporary driver reused the pilot's launch plans, supervision, loopback
authentication, limits and request functions. It verified both plans before
timing any launch, then checked the input files' device, inode, size, mode
and change time between launches. The process environment used fresh keys
and ports. Runner output was filtered to fixed CUDA and draft markers.
The comparison did not alter installed runners or route user requests.

The pilot compares the ordinary b13146 llama.cpp path with RustingStrata
1.8.5 at zero and two requested MTP drafts. Each configuration gets a
preparatory launch. For the three measured rounds, rotate the order through
these configurations so each occupies each position once. The model worker
restarts for every trial. Keep one private compiled-kernel directory for
llama.cpp and another shared by the two RustingStrata configurations.
Kernel reuse is permitted. A hit is not guaranteed.

Reject a truncated GGUF before spawning either worker. A successful
authenticated `GET /v1/models` and a refused request without a key establish
an available private endpoint. The initial RustingStrata process passed that
listener check in 93 ms, before the first model generation. Readiness for
inference must require a completed request. A new process can still have
substantial compilation time ahead.

The three extra non-streaming checks used temperature zero, thinking disabled,
a 64-token cap and separate requests. They asked for the result of 13 minus 4,
the exact sequence of digits 1 through 8 with single spaces, and the first
label after 72 repetitions of a distractor sentence. The expected outputs
were `9`, `1 2 3 4 5 6 7 8` and `copper`.

## Evidence to check at startup

The private listener returned one model in `data` with
`id=qwen3.6-35b-a3b` and `object=model`. The two-draft RustingStrata process
logged `cuda device 0`, `NVIDIA RTX A5000` and `10496 experts on the GPU`
on standard error. Messages included `MTP drafts accepted 60/90`,
`MTP drafts accepted 60/83` and `MTP drafts accepted 85/85`. Check a
positive proposal denominator and account for the worker PID in CUDA
telemetry. The log fragment `GPU memory: 2620 MB` was not a total memory
bound. That process peaked at 20,766 MiB of sampled GPU allocations.

The preparatory launches completed the three extra non-streaming answers
exactly. The completion counts for subtraction, repetition and lookup were
2, 16 and 3 on llama.cpp and 1, 15 and 2 on the two-draft RustingStrata
process. Exact text can correspond to different reported token counts.

## Client interruption

Each preparatory process first generated 1,024 tokens on a counting task
while `nvidia-smi pmon` sampled its PID. The next request used the same
prompt with a 2,048-token cap. The client closed the connection at the
first visible text. After 1.25 seconds, the monitor collected three more
samples. A separate arithmetic request then had to return the correct
answer on the same process.

| Runner | Uninterrupted 1,024 tokens | Active SM % | Closed at | Post-close SM % | Correct follow-up |
| --- | ---: | --- | ---: | --- | ---: |
| llama.cpp | 11.30 s | 66, 69, 49 | 120 ms | 32, –, – | 118 ms |
| RustingStrata, zero drafts | 9.52 s | 74, 78, 82 | 76 ms | 19, –, – | 252 ms |
| RustingStrata, two drafts | 4.82 s | 95, 96, 97 | 67 ms | 11, –, – | 213 ms |

SM denotes streaming multiprocessor utilization. A dash is a missing
utilization reading for that PID. The active samples and prompt follow-up
support interruption. They cannot establish the exact time GPU work
ended or prove an immediate stop. The separate process teardown test
below checks release of worker resources.

## Interleaved restarts on December 16

The preparatory order was RustingStrata with two drafts, llama.cpp, then
RustingStrata with zero drafts. Their times through first answer were
265.74, 10.90 and 9.74 seconds. The first RustingStrata launch compiled
kernels. The zero-draft process could reuse those kernels. These three
launches are outside the following comparison.

Each row covers three new workers, 12 short and 12 long requests.
All timed outputs reached 128 tokens. Each two-draft worker reported
proposals, and no zero-draft worker reported any. First text and total
refer to warm requests. The ten-request estimate is median launch through
first answer plus nine median warm totals.

| Runner | Launch through first answer in run order (s) | Tokens/s | First text median / p95 (ms) | Median total (s) | Ten requests (s) | Peak GPU / host (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| llama.cpp | 11.18, 15.79, 11.68 | 91.86 | 274 / 416 | 1.660 | 26.62 | 20,738 / 896 |
| RustingStrata, zero drafts | 10.44, 10.42, 11.30 | 108.88 | 393 / 459 | 1.581 | 24.67 | 20,748 / 22,208 |
| RustingStrata, two drafts | 9.74, 10.43, 10.07 | 140.55 | 430 / 541 | 1.308 | 21.84 | 20,766 / 22,240 |

| Runner | Short tokens/s | Short first text / total (ms) | Long tokens/s | Long first text / total (ms) |
| --- | ---: | ---: | ---: | ---: |
| llama.cpp | 92.18 | 103 / 1,495 | 90.55 | 381 / 1,802 |
| RustingStrata, zero drafts | 109.20 | 331 / 1,514 | 107.35 | 449 / 1,626 |
| RustingStrata, two drafts | 141.37 | 344 / 1,277 | 138.38 | 479 / 1,402 |

**The pilot selected no replacement.** Two drafts saved an estimated 18.0%
over ten requests, but warm p95 first text increased 30.0%. Zero drafts
saved 7.3% and increased p95 first text 10.4%. The [scorer](../../../quality/src/bench/runners/score.ts)
requires savings over 10% and a p95 regression of at most 10%.

CPU input hashing for the separate interruption test overlapped the first
round. NVIDIA reported software thermal slowdown in the last round, with
readings up to 89°C. No sampled hardware thermal slowdown was observed.
Keep the original policy and repeat under thermally stable conditions
before using these small differences to select an engine.

## Answer checks

All 12 workers in the preparatory and timed trials passed standard
qualification for exact answers, streamed tools, client interruption
and simultaneous clients. All three extra non-streaming checks passed
on every worker. Each worker passed eight of nine independent cases,
including both structured tool calls. No request errors occurred in
those cases.

Every configuration missed `long-route`. Three extra probes per
configuration identified ASH as the only route named in each response.
ASH takes one day but costs 17 against a budget of 16. OAK takes two
days and costs 15, making it the fastest eligible route. This is a
decision error shared across all three configurations. No candidate
demonstrated a quality advantage on these cases.

## Process interruption and cleanup

Signal cancellation about 850 ms after spawning a live worker. If the
listener is available, start the first generation immediately so that
cancellation also exercises the pending request. In another fresh
process, interrupt a counting request with a 2,048-token cap after at
least 32 visible stream fragments. Measure from cancellation through
shutdown and verify the user scope is inactive, the PID and its CUDA
allocation have disappeared, and the loopback listener is closed.

| Runner | Startup cancellation to shutdown | Live fragments | Live cancellation to shutdown |
| --- | ---: | ---: | ---: |
| llama.cpp | 31 ms | 32 | 827 ms |
| RustingStrata, zero drafts | 806 ms | 32 | 2,448 ms |
| RustingStrata, two drafts | 835 ms | 33 | 2,452 ms |

The llama.cpp listener was still starting at the first interruption.
Both RustingStrata listeners were ready with the first generation pending.
An initial test that assumed a closed listener ended too soon. A repeat
exposed a Bun HTTP request that failed to settle on cancellation before
response headers arrived. That worker and its driver required forced
shutdown. The [pilot client](../../../quality/src/bench/runners/probe/request.ts)
now rejects the pending request directly on abort and closes the connection.
The [regression tests](../../../quality/tests/bench/validation/interruption.test.ts)
cover both waiting for headers and waiting for the first body chunk.
The table reports the successful RustingStrata reruns after this fix.
All six interruptions in the table and all 12 normal sessions passed
the resource release checks.

After the final interruption, SHA-256 checks still matched the pinned
GGUF, RustingStrata executable, NVRTC libraries and llama.cpp bundle.
The test removed its temporary weights, binaries, caches and raw
measurements after recording these aggregates.
