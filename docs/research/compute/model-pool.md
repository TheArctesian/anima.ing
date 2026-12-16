# Adaptive model pooling

C3-POOL is an experimental, two-device path for a single GGUF copy. The same model ID
works through the local model address. In-memory service stays local. The operator grants
trust at both ends and the daemon automatically makes the placement decision.

## Pairing

Use the same hub and site, confirmed device signing keys and compute authorization on
both devices. Leave model work enabled. Use a private network between machines whose
operators may see the model and its activations. Keep the RPC port on loopback.
Only use a trusted local account on each machine.

On supported machines the daemon supplies b13146 CUDA and Metal sources when the local list
is absent. Leave the list absent to use these defaults. A local list replaces the defaults.
Select local-only compute on either device to withdraw it from pairing. The Hub drops the
match immediately. A disconnected daemon must observe withdrawal or exhaust its lease.
The Mac must have the official Metal runtime installed with its verified worker beside
`llama-server`. It advertises a private IPv4 TLS endpoint when the pair is eligible.
The hub matches signed devices at one site and keeps one coordinator per worker.
Inspect **Hosting → Models** for an experimental pool. Expand the copy to see the local
GPU layers, worker layers and memory reservation. The synthetic trial rate measures
decoding with three short prompts. It excludes startup and prompt processing.

### Optional device pin

Choose an unused private port for a fixed worker.

Place a private `model-pool.json` beside `model-work.json` on the Linux x86-64 CUDA
coordinator. Substitute the real peer UUID, the worker's private address and a ceiling
in bytes for the remote reservation. For example, a ceiling of 14 GiB would use

```json
{
  "peer": "00000000-0000-4000-8000-000000000002",
  "endpoint": "192.168.1.20:43210",
  "maxBytes": 15032385536
}
```

On an Apple Silicon worker, install the verified b13146 macOS arm64 archive in a
private directory with its bundled libraries. Use the coordinator UUID and the worker's
own address. The daemon checks the executable against its built-in digest.

```json
{
  "peer": "00000000-0000-4000-8000-000000000001",
  "endpoint": "192.168.1.20:43210",
  "maxBytes": 15032385536,
  "worker": {
    "path": "/absolute/private/path/llama-b13146/ggml-rpc-server",
    "sha256": "49328546e556f1e8700ef3b3434524ac5d3ae05dbbfde288bd4616c1ddc79a3e"
  }
}
```

Restart both daemons after configuring the pair. Use a managed CUDA b13146 router with
default settings, one slot and a default or 4096-token context. Use an unpinned text
model without explicit reservation or projector. An existing resident copy blocks a
new trial. No public port, cloud credential or persistent TLS private key is needed.
Write `{"enabled":false}` to either file to stop renewing. Removing the file restores
automatic selection after restart. Keep all ordinary model validation
and machine policy checks in place.

## Estimated speed

The Library shows a projected single-stream decode range before a download. Each machine
uses the variant's actual byte size, reported accelerator, policy share and, when available,
the fit calculation's runtime and context cache. Unknown shapes and local copies assume
2 GiB overhead including cache. An explicit parameter pair such as 35B-A3B in the source
name scales active weight traffic by 3/35. Otherwise the model is treated as dense.

The heuristic adds time for successive memory tiers at effective rates of 300 GiB/s
for dedicated GPU memory, 145 for unified memory, 32 for system RAM and 1 for SSD.
Fresh measured RAM and disk rates replace the corresponding assumptions when available.
It adds 2 ms per token and a cache read above the first GiB of overhead. The range is
55–145% of the resulting rate. These scenario assumptions have no statistical confidence
level. They cannot establish that a model will load. SSD hits, specific chips, contention,
batching and long prompts can change the result substantially. Without a hardware report,
a reference GPU estimate assumes all weights are resident at 300 GiB/s.

### Learning from local requests

After three qualifying runs of the same repository and size, the Hub shows the
observed median and uses it to adjust the projection. Before that, five runs of
similar models on that machine can adjust the estimate. They must be in the same
memory tier, between half and twice the target size and in the same dense or
explicitly sparse class. A device without sufficient evidence keeps the original
estimate. Reference GPU rates never use device history.

The Hub reads up to 96 eligible receipts per device from the last 14 days,
starting after the most recent device policy change. Only copies still present on
that device contribute. See [the receipt rules](../../../contracts/compute/model-request.md#10-the-record-of-use-rtr-037).
With matching runs, use 80% of the observed median and 20% of the
bandwidth estimate, limiting the latter to half through twice the measured
rate. For similar models divide each observed rate by its bandwidth estimate.
Limit the median ratio to 0.25–4 and apply 40% of the difference from 1.
Both comparisons use a standard 2 GiB cache. Apply the resulting correction
to the estimate for the requested context. The range remains a heuristic. Client
backpressure, parallel use and hardware changes can still skew the samples.
New clients bind a receipt to the private placement record at dispatch. A split that ends
before reporting remains a split. Exclude it from local calibration, along with unknown
placements on new inventory. Older clients can only identify a split still present at
report time. Keep legacy samples separate. Group comparable samples by engine, runtime
release, backend, local layer count and context. Exact matches include the revision
and quantisation when known. Show observed waits separately from warm first-byte times.

## Daemon smoke check

On 2026-12-14 two separate Linux daemon processes ran with temporary homes, independent
enrolments and a disposable Unix socket hub fixture. The coordinator used automatic
discovery with a configured CUDA source. The second process used a pinned worker role.
Both sent signed offers. The worker presented the expected boot certificate, rejected
a client without the paired key and closed its listener on withdrawal.

A second run used the built Hub binary with a disposable PostgreSQL cluster, the runtime
database role, two synthetic same-site devices and privately forwarded Unix sockets.
The Hub confirmed both keys and recorded two signed devices. The worker TLS listener
appeared after ten seconds, rejected an unpaired client and disappeared after the
coordinator entered maintenance. Both runs used temporary daemon homes, a CUDA source
fixture and a pinned worker role with no executable. No raw worker or model was started
in these checks. The hardware measurements below used a separate
transport harness. A generation across deployed CUDA and Metal daemons remains to verify.

### End-to-end Linux load

A third check used the actual Hub and two daemon processes on one RTX A5000 machine.
Both ran under delegated user scopes. The Hub used a temporary database and signed
device requests. The coordinator had a CUDA source and the worker had an explicit pin.
An isolated `model_load` job in the test database specified a 20% automatic share for
a temporary copy of the 29 GiB Qwen4-35B-A3B UD-Q3_K_XL shards. The b13146 CUDA 12.8
archive needed compatible CUDA runtime and cuBLAS libraries in the loader search path.
On this host those libraries were available only in another runtime's installation.
Making them available to the temporary bundle enabled CUDA. Check `llama-server
--list-devices` in the runtime environment before relying on GPU acceleration.

The planner chose five local CUDA layers and 22 worker layers. The rest stayed on CPU.
The worker reservation was 12,282,009,600 bytes. Three 16-token trials completed in
7.21 seconds total, with a combined decode rate of 12.16 tokens/s. The managed load
including those trials took 55.3 seconds. The Hub marked the job done. Switching the
coordinator into maintenance closed the peer listener. No inference process remained
after shutdown. Temporary runtimes and weights were removed. Sharing one physical
GPU tests the protocol, launch and cleanup. These rates cannot predict a LAN split
across independent devices or establish a win over local service.

### Default installation and held-out projections on 2026-12-15

The Linux daemon at 821d7d772 ran in a temporary delegated scope on Pop!_OS with
an RTX A5000 (24,564 MiB), 93 GiB of host memory, an isolated keyring and
a disposable Hub. The Mac used a separate home and a mutually authenticated
relay to the disposable Hub. Its SSH session refused a native Keychain write.
Only the Mac test build substituted private disposable credential files.
This does not qualify native enrolment. The production Keychain path is unchanged.

Both daemons installed b13146 through the model queue without a sources file.
CUDA included the pinned runtime libraries and Metal included the worker.
The Linux CPU bundle also installed on this GPU host. This leaves a clean
CPU-only machine to check.
The Hub matched both devices. For local service the default path kept CUDA
on the desktop. The test copied both cached shards of
`unsloth/Qwen4-35B-A3B-GGUF` UD-Q3_K_XL at
`85a51187d937d87d799be9a10fa30732ee31432c`, checked the two SHA-256 hashes
and seeded a completed pull in the test database. This skips network pull
qualification. It exercised the actual report, automatic load, fixed validation,
model address, dispatch and usage routes. No real prompt or answer was recorded.

Two subsequent cancellation requests exercised the same model address. An
unauthenticated status read returned 401. Authenticated status showed loading,
DELETE returned 200, the waiting chat returned 409 and status changed to
cancelled. In the second run cancellation followed queueing of the automatic
load. The Hub recorded it as stopped. No generation was replayed.

Use `anima model fit qwen4 --context-tokens 4096` on the serving machine to
record the initial forecast. With an isolated model address and a private
`ANIMA_MODEL_KEY`, run the following from the checkout. Change the model,
range, session and port to match the test. Freeze the second forecast before
running the second session.

```sh
bun quality/src/bench/serving/run.ts record --model qwen4:q3 --port 46989 --arm desktop --session 1 --tokens 64 --warm 4 --cold --range 18.484,48.732 --out base.json
bun quality/src/bench/serving/run.ts record --model qwen4:q3 --port 46989 --arm desktop --session 2 --tokens 64 --warm 20 --range 47.855,126.163 --out held.json
```

The [first 26 measurements](serving-2026-12-15.csv) use native timing, one sequential
client, zero cached prompt tokens and short and long synthetic prompts.
The cold request took 35.19 s to first token and 35.85 s total with the
router already running. The estimator had received three receipts when the
second forecast was read. All 26 arrived with placement and local decode data.
Exclude the initial five requests and the second session's warmup.

| 20 later requests | Original estimate | Calibrated estimate |
| --- | ---: | ---: |
| Predicted tokens/s | 18.48–48.73 | 47.85–126.16 |
| Range width in tokens/s | 30.25 | 78.31 |
| Median absolute percentage error of midpoint | 59.99% | 4.11% |
| Within the range | 0/20 | 20/20 |

Median decode was 84.00 tokens/s. Median and p95 times to first token were
456 and 663 ms. Total times were 1.248 and 1.453 s. The wider range and single
hardware tier limit the conclusion. Compilation was active in the background.
This sample measures prediction quality. It cannot establish a win over another
engine or a split.

A separate 35% memory-share load on the same build peaked at 8,582 MiB of
sampled GPU process memory against 8,597 MiB allowed. Twenty warm, 64-token
requests to the private router had median decode of 30.23 tokens/s. An earlier
build without device fit targets exceeded that share. Exclude that run from
comparisons. Neither share is a process-level RAM limit or evidence of SSD spill.

### Restart and pressure checks on 2026-12-15

The first Mac restart exposed an ambiguous Rustls provider when both
providers were present and no earlier HTTPS request had selected one.
With 4f1c5c414 both daemons renewed after restart. The Mac accepted only the
paired connection on its private TLS listener. The actual RPC worker listened
on 127.0.0.1. The Mac was an M2 Max with 32 GiB on AC power. The disposable
credential store described above remained in use.

On the same Qwen4 copy, set each device's model share with
`anima compute policy set DEVICE --memory-share PERCENT`, unload between
sessions and use the benchmark command above with `--warm 3`. A new Linux
daemon session separated the two Mac budgets. Magnitude rejected its CUDA
plan under these limits. Anima measured the link again before reserving a worker.

| Desktop and Mac shares | Result |
| --- | --- |
| 20% and 35% | No admitted placement. The request returned 422. |
| 22% and 35% | Six local GPU layers and 17 Mac layers. The worker reserved 10,075,645,696 bytes. Mac pressure rose to warning. The fixed trial decoded at 9.56 tokens/s. The pair drained before forwarding the waiting request. |
| 23% and 16% | No admitted placement. The request returned 422. |
| 26% and 16% | Eight local GPU layers and six Mac layers. The Mac reserved 5,058,577,408 bytes and pressure stayed normal. The fixed trial decoded at 7.27 tokens/s. Four requests completed. |

The six-layer session needed 49.49 s to start and validate the split once
selected for trial. The first external request took 129.07 s to first token
and 140.26 s total, including local checks and trials. Three warm requests
had medians of 7.51 tokens/s, 10.05 s to first token and 18.53 s total.
All four receipts recorded six peer layers. None populated local decode history.
These are feasibility results under different shares. They cannot show a speedup
under equal limits or establish physical SSD spill.

Setting `--local-only true` on the Mac removed its worker and listener.
The coordinator detected loss and drained the split in about 18 s. With
the desktop share restored to 100%, the next request loaded locally. The
following warm stream decoded at 91.07 tokens/s. No request was replayed.
The data file uses `split` and `return` for these runs, with index zero
including the wait. Later changes 7d7ac4a78 and 04b088811 halve the
peer reservation ceiling for 30 minutes after a pressure drain, skip further
trials on a draining link and use a live pair's own trial for its displayed
range. The physical session predates those two refinements.

A separate fresh pull used `anima model add unsloth/Qwen3-0.6B-GGUF --name small`
and `anima model pull DEVICE small:q4_k_m`. The 396,705,472-byte variant
showed 170–449 tokens/s before download. The daemon downloaded, verified,
loaded and validated it. The first model-address request took 30.69 s to
first token. Median warm decode was 378.99 tokens/s over four requests
(`small` rows). This was a warm router with a new copy.

## Decision and limitations

The planner reads the GGUF tensor directory, applies per-device budgets and accounts for
the output, CPU weights, runtime and cache. It budgets 2 GiB per participating memory
for runtime and cache in addition to GPU headroom. For recognized sparse models it
allows up to one quarter of the CPU allocation to be nonresident with mmap. This is
an admission estimate. Actual resident memory and page-cache reclaim depend on the OS.
The byte ceiling is a trusted scheduling limit. Raw RPC does not enforce an allocation
quota against a malicious peer.

The coordinator times 16 KiB and 1 MiB echoes over the authenticated connection. When
local serving remains viable, a 50 ms small echo or 250 ms large echo is the upper
limit for starting a comparison. Three synthetic 16-token completions measure service time. Compare cold setup plus the
mean request with a measured local baseline. Do not count network transfer twice.
A split must improve the total by more than 10% without excessive first-token delay,
or allow an otherwise infeasible placement. A missing local measurement alone cannot
establish infeasibility. The threshold and probe sizes are provisional. The daemon uses a
ten-minute cooldown after losing a comparison or a peer. It does not migrate live KV.
See [the device tests](../../need-human-testing.md#ht-new-pool--adaptive-two-device-inference-c3-pool).

## DeepSeek V4 Flash under memory pressure

On December 13, 2026 the six-layer Mac split saved **37.51 seconds (11.3%)**
on six requests after warmup. The desktop alone finished the cold session **89.01
seconds sooner**. Both used a process-scoped 59 GiB desktop limit, including file
cache, with zero cgroup swap. This compares the runtimes over a separate mutual
TLS harness. It does not validate the deployed Anima pair.

| Placement | Prompt | Median first token (s) | Median total (s) | Median decode (tokens/s) | Median late desktop reads (GiB) |
| --- | --- | ---: | ---: | ---: | ---: |
| Desktop | Short | 6.38 | 38.75 | 1.94 | 1.29 |
| Six Mac layers | Short | 10.40 | 39.29 | 2.09 | 1.14 |
| Desktop | Long | 45.64 | 66.03 | 3.09 | 0.15 |
| Six Mac layers | Long | 22.62 | 41.49 | 3.34 | 0.10 |

| Placement | Startup (s) | Warmup (s) | Six requests (s) | Cold session (s) |
| --- | ---: | ---: | ---: | ---: |
| Desktop | 81.30 | 30.65 | 330.79 | 442.74 |
| Six Mac layers | 191.28 | 47.19 | 293.28 | 531.75 |

The second long prompt alone accounted for 24.53 seconds of the difference.
The earlier unrestricted direct-I/O comparison favored the desktop (153.94 s
versus 178.09 s). The memory limit and load mode both changed between studies.
Use the paired mmap results to compare under pressure. Neither comparison
justifies always splitting.

### Reproduction

Use llama.cpp b13146 on an i9-9940X desktop with 93 GiB RAM, RTX A5000
24 GiB and NVMe storage. Use a 32 GiB M2 Max on AC for the worker. Verify
all three UD-IQ2_M shards of unsloth/DeepSeek-V4-Flash-GGUF at revision
`e3aa0d6a5fa4f820d9e132ac1fd1d01e1b2b49e0`. Before launching each desktop
server, evict only its unmapped model files with POSIX_FADV_DONTNEED.
Check memory.max and memory.swap.max for the actual server process.
Use authenticated loopback llama-server with mmap, fit off, context 2048,
12 threads, one slot, batch 256, microbatch 128, no prompt cache, zero RAM
cache, no context checkpoints and reasoning off.

Run the desktop first with CUDA0 and 11 GPU layers including output. Then
add six Mac layers using RPC0,CUDA0, layer split 33,67 and 17 GPU layers.
Bind RPC only to loopback, with mutual TLS 1.3 between hosts. The median
of twelve 16 KiB echoes was 5.91 ms. CUDA held 20,406.34 MiB in both runs.
The Mac held 11,890.80 MiB. CPU weights fell from 66,303 to 54,412 MiB.
All 179 Mac samples reported normal pressure. Existing system swap fell from
12,395 to 12,339 MiB.

Measure a 20-token warmup, then three short (19–25 tokens) and three longer
(329–349 tokens) prompts at temperature zero with 64 visible tokens each.
Record first nonempty delta, stream completion and 63 divided by the elapsed
seconds between those events. All requests reported zero cached tokens.
Compare Linux process read_bytes and NVMe sectors from the midpoint of
each response to the end. Every request incurred physical reads in its
second half, including the split. The split CPU weights fit the budget,
but the working set did not stay fully resident. Decoding read 13.51 GiB
locally and 12.47 GiB with the Mac. The drive counter also includes background
I/O. Cache warming, fixed order, background builds and a small sample limit
the conclusions. The pilot uses synthetic probes and may choose different
layer counts at its 4096-token context.
