# Adaptive model pooling

C3-POOL is an experimental, two-device path for a single GGUF copy. The same model ID
works through the local model address. In-memory service stays local. The operator grants
trust at both ends and the daemon automatically makes the placement decision.

## Pairing

Use the same hub and site, confirmed device signing keys and compute authorization on
both devices. Leave model work enabled. Use a private network between machines whose
operators may see the model and its activations. Choose an unused private port. Do not
forward the RPC port. Only use a trusted local account on each machine.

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
Remove either file to stop renewing the pairing. Keep all ordinary model validation
and machine policy checks in place.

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
limit for starting a comparison. Three synthetic 16-token completions measure elapsed
service time. A split must improve the total by more than 10% or allow an otherwise
infeasible placement. The threshold and probe sizes are provisional. Charging startup
and transfer costs could change the choice for short sessions. The daemon uses a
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
