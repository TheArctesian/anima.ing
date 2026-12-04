# Record: the load test of one hub (2026-12-03)

| Item | Value |
| --- | --- |
| Document | A record of measurements. It adds no requirement (PLN-010). |
| Date | 2026-12-03 |
| Measured | A release build of `origin/dev` at `a8d0e36fed7ce7f67a786d79a557e7dfb3af2012` |
| Machine | A Docker Desktop 29.9.3 VM with 18 processors and 7.7 GiB of memory (linux/arm64, kernel 7.0.14, cgroup v2), on a Mac with an Apple M5 Pro and 48 GB |
| For | HM-D2 and HM-D8 in [hosted-mode.md](../../proposals/hosted-mode.md) (step 2 of its work order); Section 5 of [shared-pool-hosting.md](../../proposals/shared-pool-hosting.md); Solo Plus (OFR-010) in [hosted-offering.md](../../plans/hosted-offering-plan.md) |
| Files | [hub-load-test/](hub-load-test/): the image, the Compose file, the device simulator and the measurement scripts |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. Result in short

| Figure | Value |
| --- | --- |
| Memory of a hub (working set, mean) at 25 devices | 172 to 175 MiB on the three slices |
| Memory of a hub at 100 devices | 185 to 189 MiB |
| Memory of a hub at 800 devices (Solo and Solo Plus) | 220 to 231 MiB |
| Processor for each device, to 200 devices | about 0.05% of one core with direct pushes; about 0.09% through the link |
| Database growth for each device and day | about 20 MiB |
| Database for each device when the default periods are full | about 520 MiB (extrapolated) |
| A restarted hub with the free limits gives its first answer after | 3.1 s with 0 devices, 2.4 s with 25 (medians) |
| The link of a restarted hub is ready after | 2.0 s with 0 devices, 1.9 s with 25 (medians); at most 26.6 s |
| The first start, with a new database, free limits | about 10 s to the `ready` line |
| Disk of a stopped hub with no history | 70 MiB |

| Slice | Saturated, pushes direct to the hub (measured) | What saturated it | Through the link (estimate) | Devices whose history fills the disk of the slice (extrapolated, Section 6) |
| --- | --- | --- | --- | --- |
| Free (0.125 core, 0.75 GB) | between 150 and 200 devices | processor and p95 | about 100 devices | no disk size is given for it |
| Solo (0.25 core, 1.5 GB) | between 400 and 800 devices | processor and p95 | about 250 devices | about 35 devices (20 GB) |
| Solo Plus (1 core, 4 GB) | not at 800 devices | nothing | not at 800 devices | about 110 devices (60 GB) |

- Memory did not limit any slice. The highest working set was 29% of the limit of its slice.
- With the default periods, disk is the first limit of Solo and Solo Plus, long before the processor.
- All figures are from a Docker VM on a Mac, not from a pool host (Section 10).

## 2. Method

### 2.1 The stack

A hub of the pool is one system container that runs `anima-local-hub run` (HMD-011, HMD-012). That program starts and watches PostgreSQL 17 (`anima-database`, from the PostgreSQL tree of the repository), `anima-hub`, `anima-gateway`, `anima-link` and the daemon of the device "Hub". `anima-gateway` is the gateway of this stack: `anima-local-hub` starts no `guacd`. A hosted hub runs without Headscale and the Tailscale client (HMD-012). Section 1 of `shared-pool-hosting.md` still lists `guacd` and Headscale in the stack of each hub.

This test runs those same programs, in the same layout, in one Docker container for each hub ([Dockerfile](hub-load-test/Dockerfile)). It does not run the stack of `deploy/compose.yaml`. That stack is for a self-host server: it has separate containers for PostgreSQL, `guacd`, the hub and other services, so one slice limit cannot hold it. One container for each hub gives one limit for all processes, as one Incus container does.

Each hub ran in hosted mode with a test cloud key and a test public origin. The image was 413 MB. It did not hold the web client.

### 2.2 The slices

| Slice | `docker --cpus` | `docker --memory` (no swap) |
| --- | --- | --- |
| Free | 0.125 core | 0.75 GB |
| Solo | 0.25 core | 1.5 GB |
| Solo Plus | 1 core | 4 GB |

These are the working figures that this test was given. Section 5 of `shared-pool-hosting.md` gives the Solo and Solo Plus sizes. It gives no size for the free slice. `--cpus` is a hard limit: a hub never gets more, also when the machine is idle. One hub for each slice ran at the same time.

### 2.3 The devices and the dashboard

The script [sim.py](hub-load-test/sim.py) makes each device with the same calls that a real device causes:

- `createDevice` with the default check (one ICMP ping each 60 seconds), then `enrolDaemon`.
- `POST /daemon/v1/enrol`, then `POST /daemon/v1/push` each 10 seconds (contract [K8](../../../contracts/daemon-push.md)). Each push is one point with 16 series: a Linux server with 2 mounts, 1 network interface and 1 drive. K8 has no separate heartbeat request: the push shows that the daemon is alive, and the heartbeats in the database come from the checks.
- Each device has its own link address and its own connection. The script writes the PROXY header that `anima-link` writes on the socket of the hub.
- The default ping of each device went to one address on a private test network that answers. A hub refuses to ping a loopback address.

One open dashboard was signed in for the whole test. It read the device list (the first 200 devices, with their checks; 200 is the page size of the client), the tags and the sites each 15 seconds. It held the three live subscriptions of the device list (status, metrics, heartbeats). The script takes the GraphQL documents from the sources of the client. The client of the product reads one time and then follows the subscriptions. The repeated read gives enough samples for a p95, and it is a heavier load than one idle client.

The hub has its own device "Hub", which is in each figure. "0 devices" means no device other than that one.

### 2.4 The steps and the measures

The device count went 0, 10, 25, 50, 100 and 200 on the three hubs. Each step held its count for 30 minutes, after the devices were enrolled and 60 seconds more. After that, the Solo and Solo Plus hubs went to 400 and 800 devices, for 12 minutes each, and a new hub with the free limits ran 150 devices for 12 minutes. The first free hub was stopped for these last steps. The history of the earlier steps stayed in each database of the other two.

- Processor and memory of each container: from the Docker engine, each 10 seconds. Memory is the working set: use minus inactive file cache.
- Processor, RSS and PSS of each process: from `/proc` at the start, middle and end of each step. RSS counts the shared memory of PostgreSQL in each of its processes; PSS divides it between them.
- Latency: at the dashboard, from the request to the whole answer, over the socket of the hub.
- Disk: the size of each table and of the folders of the hub at the start and end of each step.

A slice is saturated at a step when one of these is true: the processor is above 80% of the limit for 10 minutes; the working set is above 85% of the limit; the p95 of a dashboard read is above 1 second.

## 3. Processor and memory

"Worst 10 min" is the highest mean over any 10 minutes of the step. "Periods throttled" is the share of the scheduler periods in which the limit stopped the hub.

### 3.1 Free (0.125 core, 0.75 GB)

| Devices | Window, min | CPU, % of one core | CPU, % of the limit: mean / worst 10 min | Periods throttled | Working set, MiB: mean / max | Max, % of the limit |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 30 | 0.8 | 6 / 7 | 3% | 152 / 168 | 22 |
| 10 | 30 | 1.3 | 10 / 11 | 2% | 160 / 173 | 23 |
| 25 | 30 | 2.1 | 17 / 18 | 3% | 173 / 189 | 25 |
| 50 | 30 | 3.5 | 28 / 29 | 7% | 180 / 197 | 26 |
| 100 | 30 | 7.1 | 56 / 61 | 27% | 187 / 206 | 27 |
| 150 (a) | 12 | 6.7 | 54 / 54 | 19% | 192 / 214 | 28 |
| 200 | 30 | 11.4 | 91 / 92 | 80% | 203 / 222 | 29 |

(a) The new hub with the free limits and a new database.

### 3.2 Solo (0.25 core, 1.5 GB)

| Devices | Window, min | CPU, % of one core | CPU, % of the limit: mean / worst 10 min | Periods throttled | Working set, MiB: mean / max | Max, % of the limit |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 30 | 0.8 | 3 / 3 | 0% | 154 / 171 | 11 |
| 10 | 30 | 1.3 | 5 / 6 | 0% | 162 / 177 | 12 |
| 25 | 30 | 2.1 | 8 / 9 | 0% | 175 / 193 | 13 |
| 50 | 30 | 3.4 | 14 / 14 | 1% | 182 / 204 | 13 |
| 100 | 30 | 6.6 | 26 / 28 | 2% | 189 / 214 | 14 |
| 200 | 30 | 10.8 | 43 / 44 | 7% | 202 / 230 | 15 |
| 400 | 12 | 16.1 | 65 / 65 | 21% | 228 / 244 | 16 |
| 800 | 12 | 24.0 | 96 / 96 | 84% | 231 / 264 | 17 |

### 3.3 Solo Plus (1 core, 4 GB)

| Devices | Window, min | CPU, % of one core | CPU, % of the limit: mean / worst 10 min | Periods throttled | Working set, MiB: mean / max | Max, % of the limit |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 30 | 0.8 | 1 / 1 | 0% | 153 / 168 | 4 |
| 10 | 30 | 1.3 | 1 / 1 | 0% | 161 / 175 | 4 |
| 25 | 30 | 2.1 | 2 / 2 | 0% | 172 / 188 | 5 |
| 50 | 30 | 3.5 | 3 / 4 | 0% | 178 / 194 | 5 |
| 100 | 30 | 6.7 | 7 / 7 | 0% | 185 / 204 | 5 |
| 200 | 30 | 11.0 | 11 / 11 | 0% | 197 / 223 | 5 |
| 400 | 12 | 16.2 | 16 / 16 | 0% | 221 / 231 | 6 |
| 800 | 12 | 25.0 | 25 / 25 | 1% | 220 / 242 | 6 |

## 4. The processes

Each cell is: RSS in MiB / PSS in MiB / processor in percent of one core. The RSS and PSS are the highest of the middle and end readings. The sum of the processes is often lower than the processor figure of the container in Section 3: a process that starts and ends between two readings (for example an autovacuum worker of PostgreSQL) is not in it.

`guacd` is not in the table, because the stack does not run it (Section 2.1). `anima-gateway` served no session.

### 4.1 Free

| Process | 0 | 10 | 25 | 50 | 100 | 150 (a) | 200 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `anima-hub` | 53 / 27 / 0.18 | 55 / 28 / 0.39 | 56 / 32 / 0.69 | 59 / 35 / 1.16 | 63 / 39 / 2.26 | 63 / 39 / 2.24 | 74 / 50 / 3.41 |
| PostgreSQL (all its processes) | 398 / 113 / 0.12 | 423 / 117 / 0.22 | 528 / 137 / 0.43 | 611 / 140 / 0.77 | 646 / 141 / 1.82 | 632 / 149 / 4.21 | 652 / 143 / 3.35 |
| `anima-link` | 28 / 16 / 0.02 | 28 / 16 / 0.01 | 28 / 17 / 0.01 | 28 / 17 / 0.01 | 28 / 17 / 0.01 | 26 / 15 / 0.01 | 28 / 17 / 0.01 |
| Daemon of the device "Hub" | 14 / 5 / 0.07 | 14 / 5 / 0.06 | 14 / 6 / 0.05 | 14 / 6 / 0.05 | 14 / 6 / 0.06 | 14 / 5 / 0.04 | 14 / 6 / 0.05 |
| `anima-gateway` | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 |
| `anima-database` | 4 / 1 / 0.06 | 4 / 1 / 0.04 | 4 / 1 / 0.04 | 4 / 1 / 0.04 | 4 / 1 / 0.05 | 4 / 1 / 0.03 | 4 / 1 / 0.04 |
| `anima-local-hub` and the init process | 4 / 1 / 0.01 | 4 / 1 / 0.01 | 4 / 1 / 0.01 | 4 / 1 / 0.03 | 4 / 1 / 0.06 | 4 / 1 / 0.05 | 4 / 1 / 0.08 |
| Sum | 504 / 163 / 0.45 | 531 / 168 / 0.73 | 638 / 195 / 1.24 | 723 / 200 / 2.06 | 763 / 206 / 4.27 | 746 / 211 / 6.59 | 779 / 218 / 6.95 |

### 4.2 Solo

| Process | 0 | 10 | 25 | 50 | 100 | 200 | 400 | 800 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `anima-hub` | 53 / 27 / 0.18 | 55 / 28 / 0.38 | 56 / 32 / 0.66 | 59 / 34 / 1.11 | 64 / 40 / 2.11 | 72 / 48 / 3.46 | 79 / 55 / 5.03 | 94 / 70 / 7.00 |
| PostgreSQL (all its processes) | 400 / 116 / 0.12 | 428 / 121 / 0.21 | 533 / 139 / 0.42 | 616 / 145 / 0.75 | 650 / 146 / 1.68 | 657 / 148 / 3.02 | 659 / 147 / 10.64 | 671 / 120 / 14.50 |
| `anima-link` | 28 / 16 / 0.02 | 28 / 16 / 0.01 | 28 / 17 / 0.01 | 28 / 17 / 0.01 | 28 / 17 / 0.01 | 28 / 17 / 0.01 | 28 / 17 / 0.01 | 28 / 17 / 0.01 |
| Daemon of the device "Hub" | 14 / 5 / 0.07 | 14 / 5 / 0.06 | 14 / 5 / 0.06 | 14 / 5 / 0.05 | 14 / 5 / 0.07 | 14 / 5 / 0.06 | 14 / 5 / 0.05 | 14 / 5 / 0.05 |
| `anima-gateway` | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 |
| `anima-database` | 4 / 1 / 0.06 | 4 / 1 / 0.05 | 4 / 1 / 0.05 | 4 / 1 / 0.04 | 4 / 1 / 0.05 | 4 / 1 / 0.05 | 4 / 1 / 0.03 | 4 / 1 / 0.03 |
| `anima-local-hub` and the init process | 4 / 1 / 0.01 | 4 / 1 / 0.01 | 4 / 1 / 0.02 | 4 / 1 / 0.03 | 4 / 1 / 0.05 | 4 / 1 / 0.08 | 4 / 1 / 0.10 | 4 / 1 / 0.14 |
| Sum | 507 / 166 / 0.45 | 536 / 172 / 0.71 | 642 / 197 / 1.21 | 727 / 205 / 1.99 | 767 / 211 / 3.98 | 782 / 222 / 6.68 | 791 / 228 / 15.87 | 818 / 215 / 21.73 |

### 4.3 Solo Plus

| Process | 0 | 10 | 25 | 50 | 100 | 200 | 400 | 800 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `anima-hub` | 53 / 27 / 0.18 | 55 / 28 / 0.39 | 56 / 32 / 0.68 | 59 / 34 / 1.13 | 62 / 38 / 2.20 | 70 / 46 / 3.58 | 76 / 52 / 5.13 | 88 / 64 / 7.79 |
| PostgreSQL (all its processes) | 402 / 118 / 0.12 | 429 / 122 / 0.21 | 532 / 137 / 0.42 | 607 / 140 / 0.76 | 648 / 144 / 1.67 | 654 / 145 / 3.02 | 656 / 144 / 10.69 | 629 / 116 / 14.39 |
| `anima-link` | 26 / 14 / 0.02 | 26 / 14 / 0.01 | 26 / 15 / 0.01 | 26 / 15 / 0.01 | 26 / 15 / 0.01 | 26 / 15 / 0.01 | 26 / 15 / 0.01 | 26 / 15 / 0.01 |
| Daemon of the device "Hub" | 14 / 5 / 0.07 | 14 / 5 / 0.06 | 14 / 5 / 0.05 | 14 / 5 / 0.05 | 14 / 5 / 0.06 | 14 / 5 / 0.06 | 14 / 6 / 0.05 | 14 / 5 / 0.05 |
| `anima-gateway` | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 | 4 / 1 / 0.00 |
| `anima-database` | 4 / 1 / 0.06 | 4 / 1 / 0.05 | 4 / 1 / 0.05 | 4 / 1 / 0.04 | 4 / 1 / 0.06 | 4 / 1 / 0.05 | 4 / 1 / 0.03 | 4 / 1 / 0.03 |
| `anima-local-hub` and the init process | 4 / 1 / 0.00 | 4 / 1 / 0.01 | 4 / 1 / 0.02 | 4 / 1 / 0.03 | 4 / 1 / 0.06 | 4 / 1 / 0.08 | 4 / 1 / 0.10 | 4 / 1 / 0.15 |
| Sum | 506 / 166 / 0.45 | 535 / 171 / 0.73 | 639 / 193 / 1.23 | 717 / 198 / 2.02 | 761 / 205 / 4.05 | 775 / 215 / 6.81 | 783 / 220 / 16.02 | 767 / 203 / 22.42 |

## 5. Latency of the dashboard reads

The device list is the largest read. A push is the request of a daemon; it is here because it shows when a hub falls behind.

### 5.1 Free

| Devices | Device list: p50 / p95, ms | Tags: p95 | Sites: p95 | Daemon push: p50 / p95, ms | Reads that failed | Pushes that failed |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 40 / 123 | 40 | 14 | none | 0 of 360 | 0 of 0 |
| 10 | 45 / 110 | 68 | 2 | 6 / 8 | 0 of 360 | 0 of 1,801 |
| 25 | 87 / 204 | 92 | 2 | 5 / 7 | 0 of 363 | 0 of 4,501 |
| 50 | 148 / 258 | 96 | 2 | 5 / 25 | 0 of 360 | 0 of 9,006 |
| 100 | 387 / 592 | 96 | 93 | 6 / 218 | 0 of 360 | 0 of 18,019 |
| 150 (a) | 296 / 494 | 101 | 94 | 4 / 124 | 0 of 144 | 0 of 10,830 |
| 200 | 862 / 1,394 | 100 | 101 | 222 / 2,378 | 0 of 360 | 181 of 36,255 (HTTP 503) |

### 5.2 Solo

| Devices | Device list: p50 / p95, ms | Tags: p95 | Sites: p95 | Daemon push: p50 / p95, ms | Reads that failed | Pushes that failed |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 35 / 41 | 2 | 3 | none | 0 of 363 | 0 of 0 |
| 10 | 33 / 39 | 1 | 1 | 6 / 8 | 0 of 360 | 0 of 1,800 |
| 25 | 36 / 64 | 1 | 1 | 5 / 7 | 0 of 360 | 0 of 4,505 |
| 50 | 42 / 105 | 2 | 1 | 5 / 6 | 0 of 360 | 0 of 9,008 |
| 100 | 120 / 199 | 43 | 1 | 5 / 8 | 0 of 360 | 0 of 18,024 |
| 200 | 272 / 353 | 80 | 71 | 5 / 10 | 0 of 360 | 0 of 36,123 |
| 400 | 406 / 555 | 88 | 77 | 4 / 63 | 0 of 144 | 0 of 28,851 |
| 800 | 625 / 1,431 | 88 | 2 | 144 / 2,360 | 0 of 144 | 232 of 57,634 (HTTP 503) |

### 5.3 Solo Plus

| Devices | Device list: p50 / p95, ms | Tags: p95 | Sites: p95 | Daemon push: p50 / p95, ms | Reads that failed | Pushes that failed |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 34 / 40 | 2 | 2 | none | 0 of 363 | 0 of 0 |
| 10 | 33 / 38 | 1 | 1 | 6 / 8 | 0 of 360 | 0 of 1,802 |
| 25 | 37 / 42 | 1 | 1 | 5 / 7 | 0 of 360 | 0 of 4,507 |
| 50 | 39 / 45 | 1 | 1 | 5 / 6 | 0 of 360 | 0 of 9,010 |
| 100 | 50 / 62 | 1 | 1 | 5 / 8 | 0 of 360 | 0 of 18,031 |
| 200 | 75 / 84 | 1 | 1 | 5 / 8 | 0 of 360 | 0 of 36,117 |
| 400 | 99 / 138 | 1 | 1 | 3 / 7 | 0 of 144 | 0 of 28,860 |
| 800 | 98 / 150 | 1 | 1 | 3 / 6 | 0 of 144 | 0 of 58,231 |

## 6. Disk

### 6.1 Growth

| Devices | Slice | Database growth in the window, MiB | MiB for each device and day | Rows for each device and day: samples / minute / heartbeats |
| --- | --- | --- | --- | --- |
| 10 | Free | 4.3 | 20.4 | 141,576 / 23,596 / 1,727 |
| 25 | Free | 11.4 | 21.8 | 139,460 / 23,243 / 1,548 |
| 50 | Free | 20.8 | 19.9 | 138,923 / 23,243 / 1,490 |
| 100 | Free | 40.6 | 19.5 | 138,573 / 23,071 / 1,458 |
| 150 (a) | Free | 24.3 | 19.4 | 138,524 / 23,406 / 1,453 |
| 200 | Free | 83.1 | 19.9 | 138,493 / 23,015 / 1,442 |
| 10 | Solo | 4.4 | 21.2 | 141,622 / 23,591 / 1,726 |
| 25 | Solo | 11.1 | 21.2 | 139,588 / 23,244 / 1,552 |
| 50 | Solo | 20.8 | 20.0 | 138,881 / 23,208 / 1,493 |
| 100 | Solo | 40.6 | 19.5 | 138,548 / 23,059 / 1,464 |
| 200 | Solo | 83.4 | 20.0 | 138,421 / 22,994 / 1,450 |
| 400 | Solo | 70.2 | 21.0 | 138,352 / 23,016 / 1,443 |
| 800 | Solo | 132.1 | 19.8 | 137,408 / 22,552 / 1,432 |
| 10 | Solo Plus | 4.3 | 20.8 | 141,775 / 23,591 / 1,731 |
| 25 | Solo Plus | 11.2 | 21.5 | 139,805 / 23,367 / 1,548 |
| 50 | Solo Plus | 21.0 | 20.2 | 138,991 / 23,319 / 1,491 |
| 100 | Solo Plus | 40.6 | 19.5 | 138,647 / 23,058 / 1,464 |
| 200 | Solo Plus | 83.1 | 19.9 | 138,409 / 22,995 / 1,452 |
| 400 | Solo Plus | 70.0 | 21.0 | 138,358 / 23,017 / 1,445 |
| 800 | Solo Plus | 130.6 | 19.5 | 138,347 / 23,648 / 1,441 |

The figure for each device divides the whole growth by the device count, so it includes the small growth of the hub itself. From 50 to 800 devices the figure is steady: **about 20 MiB for each device and day**, in the database. The metrics store of the hub is that database.

At 200 devices the parts of this growth were:

| Data | Rows for each device and day | Bytes for each row, with indexes | MiB for each device and day | Kept by default | MiB for each device when the period is full |
| --- | --- | --- | --- | --- | --- |
| Raw metric samples (one for each series and push) | 138,240 | 122 | 16.1 | 30 days | 483 |
| Metrics by minute | 23,040 | 153 | 3.3 | 7 days | 23 |
| Metrics by hour | 384 | about 180 | 0.07 | 90 days | 6 |
| Metrics by day | 16 | about 180 | 0.003 | 730 days | 2 |
| Heartbeats of the ping check | 1,440 | about 105 | 0.15 | 30 days | 4 |
| Uptime by minute and by hour | 1,464 | about 130 | 0.18 | 7 and 90 days | 2 |
| Sum | | | about 20 | | **about 520** |

The last column is an extrapolation: the test ran for hours, not for 30 days. With it:

| Devices | Database when the periods are full, at 30 days of raw samples | The same, at 7 days of raw samples and heartbeats |
| --- | --- | --- |
| 10 | about 5 GiB | about 1.5 GiB |
| 25 | about 13 GiB | about 3.6 GiB |
| 100 | about 51 GiB | about 14 GiB |
| 200 | about 102 GiB | about 29 GiB |

- The raw samples are most of the disk. Each series of a device takes about 1 MiB a day. A device with more mounts, interfaces or drives has more series and uses more.
- The operator of a hub can set the period of metrics and heartbeats from 1 to 400 days.
- No file system compression was on. A pool host that compresses would use less; that is not measured.

### 6.2 Other disk

- A stopped hub with no history used 70 MiB (Section 8).
- The write-ahead log of PostgreSQL grew with the load: about 250 MiB at 200 devices and about 800 MiB at 800. Its limit in this hub is 1 GiB.
- The log of `anima-hub` is bounded: one file of 8 MiB and one older file. The hub writes one line for each push, so at 200 devices the two files held about one hour of log.
- At the end of the 200-device step, after about 3 hours of history, each of the three hubs used about 460 MiB: 188 MiB of database, 240 MiB of write-ahead log and 10 MiB of logs, with the rest of the database cluster. At the end of the 800-device step, the Solo and Solo Plus hubs used 1.2 to 1.3 GiB, mostly write-ahead log.

## 7. Where each slice saturates

| Slice | Saturated, pushes direct to the hub (measured) | What saturated it | Through the link (estimate) | Devices whose history fills the disk of the slice (extrapolated, Section 6) |
| --- | --- | --- | --- | --- |
| Free (0.125 core, 0.75 GB) | between 150 and 200 devices | processor and p95 | about 100 devices | no disk size is given for it |
| Solo (0.25 core, 1.5 GB) | between 400 and 800 devices | processor and p95 | about 250 devices | about 35 devices (20 GB) |
| Solo Plus (1 core, 4 GB) | not at 800 devices | nothing | not at 800 devices | about 110 devices (60 GB) |

- **Free.** At 100 devices the hub used 56% of the limit (worst 10 minutes 61%), with a p95 of 592 ms for the device list. The new hub with 150 devices used 54%, with a p95 of 494 ms. At 200 devices it used 91% (92%), the p95 was 1.39 s, and 181 of 36,255 pushes got HTTP 503. A straight line from 100 to 200 devices puts the 80% point near 170 devices.
- **Solo.** At 400 devices: 65% of the limit, p95 555 ms. At 800 devices: 96%, p95 1.43 s, and 232 of 57,634 pushes got HTTP 503. A straight line puts the 80% point near 600 devices.
- **Solo Plus.** At 800 devices: 25% of the core, p95 150 ms, 6% of the memory.
- After an HTTP 503, the simulator sent the point again later, as the daemon does.
- Above 200 devices the dashboard still read one page of 200 devices. A client that reads more pages adds load.
- **Through the link** is an estimate. It adds 0.033% of one core and 0.6 MiB to each device (Section 9), a rate that was measured only to 25 devices.
- The last column uses the disk sizes of Section 5 of `shared-pool-hosting.md` and about 1 GB for the write-ahead log and an empty database. The 80% disk prompt of its Section 3 would come at about 27 devices for Solo and about 85 for Solo Plus.

## 8. A stopped hub, the start and the idle hub (HM-D8)

A fourth hub with the limits of the free slice was stopped and started with `docker stop` and `docker start` ([wake.py](hub-load-test/wake.py)). The times are from the start of the container. Each cell gives the median and the range.

| Figure | 0 devices | 25 devices |
| --- | --- | --- |
| Stop | 0.8 s (0.3 to 1.3), n=10 | 0.9 s (0.8 to 1.4), n=10 |
| The `ready` line of `anima-local-hub` | 0.4 s (0.35 to 0.58), n=10 | 0.4 s (0.28 to 0.53), n=10 |
| First answer to a daemon push | 3.1 s (2.8 to 3.6), n=5 | 2.4 s (2.2 to 3.4), n=5 |
| The link is ready | 2.0 s (1.45 to 2.3), n=10 | 1.9 s (1.46 to 26.6), n=10 |
| Disk of the stopped hub (data volume) | 70 MiB (database 70 MiB, of which write-ahead log 32 MiB) | 75 to 81 MiB after 10 to 30 minutes of data |

- The first start from empty volumes (new database and all migrations), one hub with the free limits and 0 devices: the `ready` line came after 10.2, 10.5 and 10.6 seconds, and the link was ready after 9.0 to 10.3 seconds. When four hubs started at once, the line came after 6.8 and 5.4 seconds (free limits), 2.2 seconds (a quarter core) and 0.8 seconds (one core), one run each, before the link was ready. The first answer was not measured at a first start.
- The `ready` line comes before the hub answers. The socket accepted a connection at about 0.4 seconds, and the first answer came 2 to 4 seconds after the start. Use the answer, not the line, as the time to ready.
- With 25 devices that pushed each 10 seconds, all of them had an accepted push again 7.6 to 8.5 seconds after the `ready` line. Most of this time is the wait of the simulator before it tries again.
- In 3 of 10 starts with 25 devices the link was slow: ready after 8.9, 9.7 and 26.6 seconds. In the slowest, the public relay did not carry the messages of the hub at the first try: `anima-link` ended, started again after 10 seconds, and was then ready. This is close to the 30 seconds of HMD-026. The cause of the other two was not read.
- A running hub with 0 devices and no client open used 112 MiB of memory (working set; 87 MiB anonymous) and 0.9% of one core, over 5 minutes.

## 9. The link: real joined devices

The other steps wrote the link header themselves, so `anima-link` of the hub carried no device. This step joined real `anima-link device` processes to the fourth hub with invites of the hub, and sent the pushes through them ([linkdevs.py](hub-load-test/linkdevs.py)). All paths were direct, on one Docker network. Each window was 5 minutes. The hub used the default public relay of the link, with test keys that exist only in this test.

| Joined devices | `anima-link` of the hub: PSS | `anima-link` of the hub: % of one core | Whole hub: working set | Whole hub: % of one core |
| --- | --- | --- | --- | --- |
| 0 | 12.2 MiB | 0.01 | 116 MiB | 0.5 |
| 10 | 20.5 MiB | 0.36 | 165 MiB | 1.5 |
| 25 | 27.5 MiB | 0.77 | 179 MiB | 2.8 |

- Each joined device added about 0.6 MiB and 0.03% of one core to `anima-link`.
- The whole hub used about 0.09% of one core for each joined device. With the pushes direct to the hub socket (Section 3), it used about 0.05%. **So the processor figures of Section 3 are low for devices that use the link**, by about 0.03 to 0.04% of one core for each device.
- A relayed path was not measured. More than 25 joined devices were not measured.

## 10. Limits of the method

- A Docker VM on a Mac is not Incus on the pool host. The processor is arm64, the kernel is a different one, and the test has no comparison of one core of this Mac with one core of the pool host.
- The container had no `systemd` and no `journald`. An Incus system container has them, and they use memory.
- `--cpus` is a hard limit. The pool gives a slice that is guaranteed and can use more when the host is idle.
- The pushes did not go through `anima-link` (Section 9 gives the difference).
- The simulator sent only the enrol and push requests. A real daemon also renews its token near the end of it, and on Linux it can send the entries of agent threads. With `ANIMA_MANAGED_CODE=1` it also asks the hub for work each 5 seconds. The test sent none of these, so a device with managed code on uses more.
- Each simulated device was the same: 16 series and one ping check, all to one address that answers. A device that joins over the link gets no default ping check, so its check load can be lower. A device with more checks uses more.
- No remote session, file transfer, build, agent session, notification, or other kind of check ran.
- One dashboard was open. The web client was not served.
- The database was small: about 190 MiB after the 200-device step and about 430 MiB after the 800-device step. A hub with 30 days of history has tens of GiB. The latency, the processor, the memory and the daily removal of old data at that size are **not measured**.
- The processor and the latency depend on the history too, not only on the device count. In the 100-device step of the free hub, the processor went from 5.9% to 7.5% of one core in 30 minutes. The new hub with 150 devices used less processor (6.7% against 7.1%) and answered faster than the older hub with 100. So a hub with weeks of history probably uses more than these tables show.
- The steps were short, and the steps of 150, 400 and 800 devices were 12 minutes. A memory leak or a slow growth over days does not show.
- The three hubs shared one VM disk, and the Mac had other work at the same time.

## 11. What the figures suggest

These are readings of the figures. They decide nothing.

### 11.1 The usage line (HM-D2)

- **Memory does not separate a small hub from a large one.** From 0 to 200 devices the working set went from about 150 to about 200 MiB (without the memory of the link, Section 9). A line on memory would not act.
- **Processor grows with the devices**: about 0.05% of one core for each device with direct pushes (to 200 devices; less above, where the device list reads one page), about 0.09% through the link. Section 3 of `shared-pool-hosting.md` prompts at 80% of a slice for 3 days.
- **Disk grows fastest.** About 20 MiB for each device and day, and about 0.5 GiB for each device when the default periods are full. For a free hub that sleeps, the disk stays while the processor and the memory do not.
- So a usage line on disk, or on the number of devices together with a period of history, follows the load of a hub. The period of the raw samples is the largest lever: 7 days in place of 30 gives about 150 MiB for each device in place of 520 MiB.

### 11.2 A sleeping hub (HM-D8)

- **Start time.** A hub with the free limits answered 2 to 4 seconds after its start, with 0 or 25 devices. Each of the 20 restarts was under the 30 seconds of HMD-026, also to a ready link. The answer has a wide margin. The link does not always: the slowest start took 26.6 seconds, because of the public relay.
- **What to measure as "ready".** The `ready` line comes 2 to 4 seconds before the first answer. A measure of the start must use an answer or the link.
- **First start.** The first start, with a new database, took about 10 seconds on the free limits.
- **A sleeping hub** uses disk only (HMD-024): 70 MiB when it is new, and more with its history (about 460 MiB after about 3 hours with 200 devices). Its history stays on disk while it sleeps.
- **A running idle hub** used 112 MiB of memory here. The pool measured 308 MiB in an Incus container on 2026-11-17 (HM-D8). This test does not explain the difference, so do not use its memory figure for the pool without a measurement there.

### 11.3 The devices of each slice

- The working figure of Section 5 of `shared-pool-hosting.md`, about 10 devices for a shared slice, is far below what the processor, memory and latency limits permitted here, also with the estimate for the link.
- The guide of about 10 to 25 devices for Solo is inside each limit. With 25 devices and the default periods, the database is about 13 GiB of the 20 GB of disk.
- Disk comes first. Solo holds about 35 devices and Solo Plus about 110 with 30 days of raw samples. A shorter period, compression on the host, or more disk moves these numbers.
- The free slice carries 100 devices with direct pushes at about half of its processor limit. For devices on the link, the estimate for its limit is about 100.
- These numbers need a check on a pool host with a database of full age before a page states them.

### 11.4 The size of Solo Plus

- The measured load did not need the size of Solo Plus. At 200 devices a hub used 11% of one core and at most 223 MiB; at 800 devices it used 25% of one core and 6% of 4 GB.
- At 100 to 200 devices, the device numbers of Section 5 for Solo Plus, the processor and the memory have a wide margin. The disk does not: 100 to 200 devices need about 51 to 102 GiB at the default periods, and Section 5 gives 60 GB, which holds about 110 devices.
- One core makes reads faster. At 200 devices the p95 of the device list was 84 ms on Solo Plus, 353 ms on Solo and 1.39 s on the free slice.
- The test ran no remote desktop session, file transfer or other work that the hub carries for a person. A reason for the dedicated core and the 4 GB can be there, and it is not measured.

## 12. How to run the test again

From the root of the repository, build the image:

```bash
docker build -f docs/research/hosting/hub-load-test/Dockerfile -t anima-loadtest-hub:local .
```

In `docs/research/hosting/hub-load-test/`, write `test.env` (Git ignores it) with `ANIMA_LOADTEST_CLOUD_KEY` (any random text) and `RESULTS` (an absolute folder with a `<slice>/ctl` and a `<slice>/out` folder for each slice). Then:

```bash
docker compose -p anima-loadtest --env-file test.env up -d
RESULTS=<folder> python3 measure.py --slices free,solo,plus --steps 0:30,10:30,25:30,50:30,100:30,200:30
RESULTS=<folder> python3 measure.py --slices solo,plus --steps 400:12,800:12
RESULTS=<folder> python3 measure.py --slices d8 --steps 150:12
RESULTS=<folder> python3 report.py free,solo,plus,d8 > figures.json
docker compose -p anima-loadtest --env-file test.env --profile links down -v
```

`d8` is the fourth hub, with the free limits; it must have an empty database for the 150-device step. `report.py` writes the figures as JSON; the tables of this record come from them. [wake.py](hub-load-test/wake.py) measures the stop and the start, and [linkdevs.py](hub-load-test/linkdevs.py) joins real link devices. The raw readings of this run are not in the repository.
