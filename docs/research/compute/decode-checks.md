# Local serving and decode calibration

On December 14, 2026, a disposable Hub, PostgreSQL database, Linux daemon and
model address served a local copy of Qwen4-35B-A3B UD-Q3_K_XL on the RTX A5000
(24 GiB) with 93 GiB of system RAM. The fixture registered the existing two shards
as a completed pull, provided a verified llama.cpp b13146 CUDA installation and
used private credentials. It exercised the real routing and inference path from
that point. It did not test downloading weights. No global memory settings changed.

## Cold requests and estimates

Start with no model server. Send two simultaneous streaming requests for the same
copy with `Anima-Wait: 900`, temperature zero and 64 generated tokens, then send three
more sequentially. Check the engine, node and copy headers and terminal events.
Query `modelFits` after the ten-second usage reporting interval. Inspect
`speed { low high basis }` on the serving machine.

The first two requests shared one load and one validation. All five streams
completed on llama.cpp. The first two receipts recorded 87.176 and 89.015 seconds
waiting. The five generation times were 748, 634, 625, 631 and 628 ms, a median of
101.43 tokens/s. The Hub used all five samples and projected 60.40–159.25 tokens/s
with the fixture's model shape. This checks the [calculation](model-pool.md#learning-from-local-requests)
and sample attribution. The same five samples informed that range, so this run
does not measure prediction error on unseen models.

With a 35% device policy, stopping the disposable router and child after both
responses caused the next request to refresh inventory and start a new load.
It returned 64 tokens after a 60.704-second wait. No request was active when
the processes stopped.

## Magnitude

The [standalone pilot](magnitude-pilot.md#run-a-check) on this model used
a 30 GiB weight cap, 20 GiB GPU budget and 1024 MiB cache allowance under a
38 GiB process group limit with swap disabled. The probe passed, the answer
to seven plus four was 11, and the worker exited gracefully. The startup plan
reported 20,117,104,028 bytes. A repeat with 1 GiB GPU budget and 1023 MiB
cache allowance refused the load. Both workers exited.

## Physical peer under pressure

A second signed device used an M2 Max MacBook Pro with 32 GiB of unified
memory on AC power and the verified b13146 Metal worker. The disposable Mac
build used an in-memory credential adapter because the SSH session had no
default login Keychain. The operator's enrolled daemon was left alone.
The test used a private mutual TLS relay to the disposable Hub, separate from
the daemons' own encrypted peer transport. Neither machine had a pool pin.

Both devices confirmed their signing keys. The Mac advertised a private TLS
listener. The desktop measured a 23.374 ms small echo and 88 ms for 1 MiB.
macOS reported warning pressure. The worker correctly offered zero bytes.
With a 23% automatic desktop share, Magnitude rejected the GPU budget and
the job failed admission. On maintenance and shutdown the listener disappeared.
This verifies discovery and the pressure refusal. It leaves a successful
Metal generation, loss of a peer during streaming and stock Keychain enrollment
open under [the device check](../../need-human-testing.md#ht-431--adaptive-two-device-inference-c3-pool).
