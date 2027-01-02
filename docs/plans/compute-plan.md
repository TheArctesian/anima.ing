---
kind: Plan
state: In progress
evidence: Version 0.9 (2026-12-15) adds automatic serving improvements and parallel delivery in Section 12.6 (R-888). Version 0.8 (2026-12-11) links the proposed Extensions handoff (R-840). Existing approvals stay in force. R-705 (2026-12-04, first-hand) decides OD-E33 of the extensions plan: CMP-013 has one exception, the route of the model gateway for a cloud model. R-537 (2026-11-28, first-hand) decides OD-C31 (a): CHAT-008 to CHAT-045 and CH1 to CH20 are approved as the Chat mode of the Code page (R-538). R-205 (2026-11-18, first-hand) decides OD-C21: tools are in stage 1. R-197 (2026-11-18, first-hand) decides OD-C12 to OD-C20; Section 8.1 follows the four "no" answers (cloud models, a title tool, side by side in stage 1, tools with a grant). R-196 (2026-11-18) gives the direction of a full chat page. R-165 (operator, 2026-11-18, through the orchestrating session: "go with A") approves Level 1 of version 0.3: Sections 1 to 9, 11 and 12, the tasks L1-1 to L1-21 and the optional member of K8 of task L1-1, and decides OD-C6 to OD-C11 as each row recommended. R-283 (operator, 2026-11-20) withdraws the condition of a start of R-165: the tasks of Section 12.4 can start, in their order and with the needs of each row. Version 0.4 (2026-11-18) writes these answers into version 0.3 and changes nothing else. No task of Level 1 is started. Built before: the tool inventory (CAP-020 to CAP-031): the daemon, the hub, `anima capability list` and the MCP tool (commits 1cb43b06 to a0cf53e5); its live checks HT-002 to HT-006 are open; its client section is not started (Section 11.1, CUI-010 to CUI-019). Decided on 2026-12-04: OD-C1 (R-717: the hub is the source of the hardware values). Decided earlier: OD-AI1 of [ai-direction.md](../proposals/ai-direction.md). OD-C5 is decided (R-131). Level 2 (Section 10, C4 to C6) is parked and not approved. The record of the comparison of version 0.2 with its sources is [plan-reconcile-2026-11-18.md](../research/compute/plan-reconcile-2026-11-18.md).
---

# Anima Compute Plan

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

| Item | Value |
| --- | --- |
| Document | Compute plan |
| Version | 0.9 |
| Date | 2026-12-15 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | The header of this document holds the state (PLN-020). History: For review (version 0.2, 2026-11-06). Version 0.3 (2026-11-18) changes Sections 1 to 9, 11, 12, 13 and 15 for Level 1: the model request goes directly to the compute node and the hub has no router (R-131); model work is a function of the one daemon (R-084, R-126); the network is the link, not the VPN with Headscale; the scope of [C1](../work-items/compute/C1.md) and [C2](../work-items/compute/C2.md) of 2026-11-07 is now text of this plan; Section 12.4 is the task table of Level 1; Section 15 gives each open decision as one question, and adds OD-C9 to OD-C11. Sections 10 and 14 did not change. Version 0.4 (2026-11-18): the operator approved Level 1 of version 0.3 and decided OD-C6 to OD-C11 (R-165); version 0.4 writes the answers into the requirements and into Section 15, adds the condition of the start (PH-C-002), makes OD-C2 agree with R-166 (the collector is a part of `anima-daemon`) and changes nothing else. Version 0.6 (2026-11-22): R-283 (operator, 2026-11-20) withdraws the condition of a start of R-165; PH-C-002, Section 12.1 and Section 12.4 say so, and nothing else changes. Version 0.7 (2026-12-04): R-734 approves the changes of Section 1.4 (SPEC-C); R-717 decides OD-C1 (Section 15.1). |
| Related | [design-spec.md](../spec/design-spec.md), [extensions-plan.md](extensions-plan.md), [ai-direction.md](../proposals/ai-direction.md), [jobs.md](../proposals/jobs.md), [hosted-mode.md](../proposals/hosted-mode.md), [one-click-plan.md](one-click/one-click-plan.md) |

This document obeys the writing rules in Section 0 of the design specification.

How to read a requirement of this version:

- The requirements of Level 1 (Sections 1 to 9, 11 and 12) are approved (R-165). A session builds from a task of Section 12.4. The condition of a start of R-165 is withdrawn (R-283).
- [Section 12.6](#126-automatic-model-serving) is approved by R-888 within the existing two-machine limit.
- Section 8.1 (CHAT-008 to CHAT-045, tasks CH0 to CH20) is approved by R-537 (operator, 2026-11-28, OD-C31 (a)), built as the Chat mode of the Code page (Section 8.0, R-538).
- R-879 authorizes the single-site, two-device experiment of Section 10.2 (C3-POOL). The rest of Level 2 and rows C4 to C6 remain parked. Section 5.2 (C3) and the row C7 are not part of R-165.
- The tool inventory (CAP-020 to CAP-031) and Section 11.1 (CUI-010 to CUI-019) have the earlier words of approval of the operator. Their text did not change.
- Where version 0.3 changed a requirement, the line "Version 0.2:" gives the old text in short form and the source of the change.
- "Planning context" means text that helps a design and that is not a requirement.
- This plan owns the requirements of the model service (PLN-016). [C1](../work-items/compute/C1.md) and [C2](../work-items/compute/C2.md) point to it.

## 1. Purpose and scope

### 1.1 Purpose

This plan lets Anima use the AI compute of the devices of the operator. It has two levels.

**Level 1: the model service.** Each compute node runs a runtime that is validated for its hardware. The operator pulls models to each node, as with Ollama or Unsloth. Each computer of the operator has one model address on its loopback interface, in the form of the OpenAI API. The model address lists the models of all nodes and sends each request directly to the node that has the model (R-131). The hub keeps the list of models and the record of use. The hub carries no request. The Models, Chat and Compute pages come after the foundation.

**Level 2: pooled models (only the C3-POOL pilot is active).** A model that is too large for one node runs across several nodes, one block of layers on each node. This needs a small framework of Anima's own (Section 10.3).

The hub decides where work can run. The compute nodes do the work. The hub never runs a model.

Level 1 has three layers ([C1](../work-items/compute/C1.md), scope of 2026-11-07):

1. Hardware signals and decisions: what a machine has, if a model fits, if a machine is permitted (Sections 3.1, 3.2 and 5.1).
2. Model setup on each machine: pulls, storage, runtimes and their supervision (Sections 3.3, 3.4 and 4).
3. One registry and the path of a request: the list of models, the model address, the choice of the node (Sections 6 and 7).

- **CMP-001.** Build only for the devices and models that the operator uses (EXT-000). Do not build a general model catalogue.
- **CMP-002.** A device takes model work only when it takes work: the one switch "takes work" of the machine (USE-004 of [jobs.md](../proposals/jobs.md); on by default on each hub, R-160). There is no second switch for compute (OD-C8, R-165). A machine that takes work serves only the models that the operator pulled to it, within its device policy (Section 3.2). Version 0.2: only when the operator sets compute on for that device.
- **CMP-003.** Model work must stay on the private network of the hub: the link (LNK-001 to LNK-008 of the one-click plan), or the VPN for a hub that uses one (Section 4.1 of the spec). Anima must not join a public compute network, for example c0mpute. Version 0.2: "the private network (Section 4.1 of the spec)" only.
- **CMP-004.** Level 1 must be complete and in use before Level 2 starts (PH-C-001).
- **CMP-005.** The hardware signals of layer 1 must come from the daemon that R-084 gave to each machine. Do not add a second reader for a value that the daemon sends (CAP-032).
- **CMP-006.** The hub must keep three states apart for each variant and each node: catalogued (it can be pulled), downloaded (a copy is on the node), and validated (the copy ran on this runtime and this hardware and gave a correct answer). A variant that can be pulled is not evidence that it runs. The model address lists only validated copies (RTR-011).
- **CMP-007.** The first release serves text with streaming, and image input for a model with vision. Each other model family of LIBM-008 is a tag of the catalogue only. Before a family is called supported, its request, job, progress and result contract must be agreed, and one model of the family must be validated end to end on a runtime (source: C1). Speech recognition on a Mac is needed for voice control (R-956); task VC9 of [voice-control-plan.md](voice-control-plan.md) has its contract and its validation.

### 1.2 Sources

This plan uses ideas from these projects. It copies no code from a project with an AGPL licence.

| Project | Licence | Idea that this plan uses |
| --- | --- | --- |
| [Ollama](https://github.com/ollama/ollama) | MIT | Pull a model by name and tag, list models, load on demand, unload when idle, the Ollama API |
| [unslothai/unsloth](https://github.com/unslothai/unsloth) | Apache 2.0 (core), AGPL 3.0 (`studio/`) | Hardware verdicts with a reason, memory fit estimate, offload planner, managed server flags, quantised GGUF and MLX model files |
| [leyten/shard](https://github.com/leyten/shard) | Apache 2.0 | Level 2: pipeline split over a WAN, speculative decoding, the `ModelRuntime` block contract |
| The 12 runtimes in Section 14 | Different | Runtimes for each hardware type, router designs, the single-site split (llama.cpp RPC) |

### 1.3 Out of scope

- Access to a model address or to a compute node from outside the private network of the hub (SEC-008).
- A key for each project, and a list of permitted models for each key. The first release has one shared key (RTR-004).
- The automatic choice of a model (SEL-004).
- Tensor parallelism across machines. It needs a fast link and one runtime on each side.
- Training across machines.
- Windows devices (Section 1.4 of the spec).

### 1.4 Changes to the design specification

Operator checkpoint 3 of the implementation plan applies. The operator must approve each change. [SPEC-C](../work-items/compute/SPEC-C.md) is the approval item. Approved (R-734, operator, 2026-12-04: "A for SPEC-C"): the changes of 1.1, 3.1, 5.3 and 13, and their text is in the specification, as the code is built. The row of 6.6 is made (task L1-3). The rows of 4.1 and 4.2 change nothing. The row of 9 is withdrawn: PLAN-RETIRE-PHASES replaced the delivery phases with the priority order.

| Spec part | Change |
| --- | --- |
| 1.1 Purpose | Add a function: a private model service on the devices of the operator. |
| 3.1 Overview | Add model work to `anima-daemon` (Section 3.3) and the model address on each computer (Section 6). Version 0.2: a compute daemon and a router on the hub. |
| 4.1 NET-005 | No change: the model address has no DNS name (OD-C7, R-165). Version 0.2: add the DNS name `ai.anima.ing`, on the VPN only. |
| 4.2 VPN-004 | No change: Level 1 builds the path between devices for the link only (OD-C11, R-165). Version 0.2: ACL rules for compute traffic. |
| 5.3 Navigation bar | Add the Models, Chat and Compute pages (Section 11). They are later delivery. |
| 6.6 Metrics, MET-002 and MET-020 | MET-002 gets one more exception: the daemon does the model work of the fixed list of CAG-003, and with it changes only its own folders (CAG-009; OD-C9, R-165, on the work route of R-160). MET-020 does not change. The text of the specification changes in the commit of task L1-3. Version 0.2: "the metrics collector stays daemonless; the compute daemon is a separate, optional program". R-084 replaced that text. |
| 9 Delivery phases | Add the compute phases (Section 12). |
| 13 Repository structure | Add the compute domain, the model work of the daemon and, in Level 2, the block adapters (Section 13). |

### 1.5 Terms

These terms add to Section 2 of the design specification.

| Term | Meaning |
| --- | --- |
| Compute node | A device that is permitted to take model work (CMP-002). |
| Daemon | `anima-daemon`, the one daemon of each machine (R-084, R-126). It reports the hardware and does the model work. Version 0.2 called it the compute daemon. |
| Runtime | An inference program, for example llama.cpp, MLX-LM or vLLM. |
| Backend | The hardware interface of a runtime: CUDA, ROCm, Metal, Vulkan, SYCL or CPU. |
| Model server | One runtime process that serves models through an OpenAI-compatible API. |
| Model | One named model in the library, for example `qwen3.8-27b`. |
| Variant | One file set of a model in one format and quantisation, for example GGUF `Q4_K_M` or MLX 4-bit. |
| Copy | One variant on the disk of one compute node. |
| Loaded copy | A copy that a model server holds in memory. |
| Validated combination | A variant, a runtime and the hardware of one node that passed the validation of CMP-006. |
| Alias | A name that the operator gives to a model for a job, for example `coder`. |
| Model address | The listener on the loopback address of a computer that answers model requests in the OpenAI form (R-131). |
| Router | The function behind the model address that finds the node for a request. It is in the Anima program on the computer of the caller. It is not in the hub. Version 0.2: a function of the hub at `ai.anima.ing`. |
| Model key | The one shared key that a caller sends to a model address (RTR-004). |
| Pin | The wish of the operator that a model stays loaded. It is a preference, not a reservation of memory (FIT-023). |
| Reservation | The memory that a loaded copy, a load in progress or an active request holds on a node (FIT-024). |
| Placement | The decision where a model runs. |
| Block, stage, coordinator, ring | Level 2 terms. Section 10 defines them. |

## 2. Architecture

```text
 A program on a computer of the operator (script, editor, AI agent, the Anima client)
        |
        |  http://127.0.0.1:<port>/v1/...  (OpenAI form; Ollama form in C2), with the model key
        v
+--- The Anima program on the same computer: the model address (R-131) ---+
|  asks the hub which node has the model          reports the use         |
+---------+-----------------------------------------------+---------------+
          | list of models, node, use (hub API)           | the model request, direct:
          v                                               |  same computer: loopback
+------------------ Hub ------------------+               |  other device: through the link
|  fleet/compute/                         |               |  (not built: task L1-12)
|  capabilities  library  placement (pure)|               v
|  copies  use                            |      +--------------------+
+---------+-------------------------------+      | Compute node       |
          ^  the daemon asks for model work      | anima-daemon       |
          |  and reports (CAG-003)               | runtime on loopback|
          +--------------------------------------| model cache        |
                                                 +--------------------+
```

A node is, for example, a Mac with MLX-LM and llama-server, or a PC with an NVIDIA GPU and llama-server. Section 3.4 has the choice of a runtime.

- **CMP-010.** The hub must not load a model, run a layer or keep hidden states.
- **CMP-011.** The runtime choice, the fit estimate and the placement must be pure functions. They take the inventory, the measurements and the configuration as parameters (CQ-020).
- **CMP-012.** The hub must keep working when all compute nodes are off. Compute is optional.
- **CMP-013.** The hub must not carry a model request or its answer (R-131), except a request for a cloud model on the route of the model gateway, which goes only to its provider and never to a node (R-705, OD-E33 of [extensions-plan.md](extensions-plan.md)). The hub gives the list of models, tells a model address which node has a model, and keeps the record of use (RTR-037).

Facts of 2026-11-18 that this section depends on:

- The link carries streams from a device to its hub. Since HM-T11 and HM-T12 (R-143) the hub can also open a TCP connection to port 22, 5900 or 3389 of a computer on its link, when the person turned that port on at the computer (HMD-048, HMD-049). No path from one device to a different device exists. R-131 says that a spike must prove that path before a requirement depends on it. Task L1-12 is that spike.
- Thus the first parts of Level 1 use one machine only: the model address and the model server are on the same computer (tasks L1-1 to L1-11). This was also to be the first version of the fallback of [bots.md](../proposals/bots.md) (BOT-049), which R-196 parked.
- [ai-direction.md](../proposals/ai-direction.md) OD-AI1 asked which document owns the model address, the list and the record of use: this plan or the model gateway (Section 4.15 of the extensions plan). R-465 (operator, 2026-11-23) gave them to the model gateway, so RTR-001 to RTR-042 moved there with their numbers (Section 6).

## 3. Compute nodes

### 3.1 Capability inventory

- **CAP-001.** For each compute node, the hub must keep these values: the backends, the accelerator name, the dedicated memory, the unified memory, the system memory, the free disk space, the CPU features and the site.
- **CAP-002.** For each backend, the daemon must give a verdict: usable, or not usable with a reason and a repair hint. Example: "ROCm: not usable, the user is not in the `render` group".
- **CAP-003.** The daemon must report the installed runtimes and their versions.
- **CAP-004.** The daemon must report the power state (mains or battery), the thermal state and whether the operator is active on the device.
  The battery part of the power state is MET-032 of [design-spec.md](../spec/design-spec.md) (R-303): it is built before the rest of CAP-004, in the tasks BT1 to BT7 below, and the rest of CAP-004 uses its readers.

  | Task | What | State | Commit |
  | --- | --- | --- | --- |
  | BT1 | K8: the kind `battery_percent` and the member `batteries` (Section 4), with the batch of a hosted hub of HM-T34 of [hosted-mode.md](../proposals/hosted-mode.md), for one approval (CON-001) | Written on the branch `hosted/hm-t34-container-metrics`; approved by R-305 | R-305 |
  | BT2 | The daemon: the Linux reader of `/sys/class/power_supply` with the rules of `os/telemetry/readings.py`, the macOS reader of its power sources, the series and the member | Built on the branch `metrics/battery`, not merged yet; the reading of a real laptop waits for HT-084 | — |
  | BT3 | The hub: keep the last `batteries` of a device, the series `battery_percent`, and give them in the query of a device | Built on the branch `metrics/battery`, not merged yet | — |
  | BT4 | `anima device show` prints the battery; the MCP tool of the device gives it (CMD-030) | Built on the branch `metrics/battery-cli`, not merged yet | — |
  | BT5 | The client: the battery beside the meters of the Devices list and its grid, the Overview of a device and the device rows of Agent usage; the mockups and their records (PLN-019) | Built on the branch `metrics/battery-display`, not merged yet; check HT-089 | — |
  | BT6 | The apps of a phone and a tablet (iPhone, iPad, Android) send `batteries` and `battery_percent` with their batch (MOB-044). For the mobile stream, not for this plan | Not started | — |
  | BT7 | Open point: a check or a notification for a low battery (20 % and 10 %). Not to be built before the operator decides it | Open | — |

- **CAP-005.** On Apple silicon, the usable memory is the GPU working-set limit of macOS, not the total memory. The daemon must report this limit.
- **CAP-006.** The hub must keep the measured tokens per second of each loaded copy. The choice of a node can use it (RTR-034).
- **CAP-032.** The values of CAP-001 to CAP-005 must come from the readers of `anima-daemon`. The daemon already sends the GPUs of a machine (`gpus` of K8: index, name, vendor) and the drives. A value that the daemon does not send is a new optional member of the push batch of K8, as the tool inventory is (CAP-029). The hub gives the values in `capabilities` (CAP-030). Version 0.2 (PH-C-000): "the daemon gives its own hardware values".

#### Tool inventory

Approved for build (operator, 2026-11-15: "lets build the two buildable ones now"; ruling number to be assigned). The first build leaves out the Apple SDKs, the simulator runtimes and the running state of the container runtime (CAP-023). The first build probes `claude` and `codex` only; a harness of AGN-009 gets a probe when the operator selects it. The graphical client is Section 11.1 (CUI-010 to CUI-019); it is not built. An agent that runs as a system unit does not see the tools in the home folder of a user. On macOS, the agent does not run the placeholder programs of Apple in `/usr/bin` when the developer tools are absent. The operator said that an AI agent "will need to know what's installed so that it can either run commands or run agents". The placement of a job uses this inventory (JOB-012 to JOB-014 of [jobs.md](../proposals/jobs.md)). The tool inventory only reads. It needs no work route.

- **CAP-020.** The daemon must report a tool inventory of its machine to the hub: the tools, the build targets and the AI agent programs.
- **CAP-021.** The tool inventory must come from a fixed list of probes in the daemon. The hub must not be able to send a probe or a command line to the daemon.
- **CAP-022.** A probe must run a program only with fixed arguments that print a version or a list. A probe must not start a build, a model or a network request.
- **CAP-023.** The first probes must cover these items:

  | Group | Items |
  | --- | --- |
  | Source control | git |
  | Rust | rustc, cargo, each installed target of rustup, cargo-nextest, sccache |
  | JavaScript | bun, node |
  | Apple | the Xcode version, each installed SDK and simulator runtime |
  | Containers | the container runtime and whether it is running |
  | Nix | nix |
  | AI agent programs | claude, codex, and each harness of AGN-009 |

- **CAP-024.** Each line must give the name and a verdict, in the form of CAP-002: usable with the version, or not usable with a reason. The reason is a fixed code (timed out, exited, no version), never text from the device. The command and the MCP tool give a fixed repair hint for each reason.
- **CAP-025.** For an AI agent program, the line must say only "installed" and the version. The probe must not read a credential file, an account name or a usage limit (LOG-007). The facts of an account that AIS-022 allows (changed by R-313, made overnight, not yet confirmed) come from the reader of agent usage and the runner of threads, never from this probe. The probe of such a program must run with an empty temporary home folder, so that it cannot read or change the folders of the account.
- **CAP-026.** The tool inventory must include the processor architecture and the operating system version.
- **CAP-027.** The daemon must send the tool inventory at start and when a probe result changes. It must check for changes each 15 minutes or less often. It must send an unchanged inventory again each 24 hours.
- **CAP-028.** The probe list and the parse of each probe output must be in `daemon-core`, with no I/O (CAG-007). The reader that runs each program is the I/O edge.
- **CAP-029.** The tool inventory must be an optional member of the push batch of K8, as `gpus` and `drives` are. K8 permits an optional member without a new version (its Section 1). Thus the daemon makes no new call and the daemon token does not change (MET-013). K8 is frozen (CON-001), so the addition carries the mark of this ruling.
- **CAP-030.** The hub must give the tool inventory of each device as `capabilities`. CAP-001 to CAP-004 join it when the model service is built. It must filter by tool name and by build target. The command is `anima capability list` and the MCP tool is `anima_capability_list` (CMD-030).
- **CAP-031.** Text in a tool inventory comes from a device. The MCP result must give it in named fields with a length limit (MCP-008).

### 3.2 Device policy

"Takes work" is the permission of a machine (USE-004 of [jobs.md](../proposals/jobs.md), proposed). The device policy says when a permitted machine takes model work (USE-009).

- **CAP-010.** The operator must set a policy for each compute node: the switch "takes work" of CMP-002, a maximum memory share, a maximum disk share for models, and quiet hours.
- **CAP-011.** A portable computer must take compute work only on mains power. This is the default, and the operator can change it. A voice request is an exception (VOC-045 of [voice-control-plan.md](voice-control-plan.md), R-956).
- **CAP-012.** If the operator is active on a client computer, the daemon can refuse new work. The operator sets this for each device.
- **CAP-013.** When a policy stops a node, the hub must drain it. The node gets no new requests. Current requests continue for 60 seconds or fewer.

### 3.3 Model work of the daemon

R-084 gave each macOS and Linux device one daemon, and said that the same daemon later does the compute work. R-126 named it `anima-daemon`. Its code is `crates/daemon` and `crates/daemon-core`. Today the daemon only reads values, connects only to the hub and listens on no port (MET-002, MET-020). Model work changes the machine: it installs a runtime, downloads files and starts processes. R-160 gave each hub the work route: the hub can give work to the daemon, and the daemon takes only the work types of a fixed list. R-165 (OD-C9) adds the model work types of CAG-003 to that list, which is one more exception to MET-002. The contract of the work route is task W1 of [projects-and-builds-plan.md](projects-and-builds-plan.md); the contract of model work is task L1-3.

Version 0.2 of this section: a separate, optional Rust binary; the hub sends commands to a port of the daemon on the VPN; an enrolment and a node token of its own.

- **CAG-001.** Model work must be a function of `anima-daemon`. Do not make a second daemon binary and do not make a second pair of crates (R-084). The daemon starts with launchd on macOS and systemd on Linux, as it does today.
- **CAG-002.** The daemon must use the enrolment and the token that it has (K8). A daemon token must not permit model work by itself: the hub gives model work only to a device that CMP-002 permits.
- **CAG-003.** The daemon must ask the hub for model work (USE-005). It must not listen on a network port for it (MET-020). The work types are a fixed list (USE-006): report, install runtime, pull variant, delete copy, start server, stop server, load, unload, measure and drain (OD-C9, R-165; R-160).
- **CAG-004.** The daemon must reject work that is not in CAG-003. It must reject runtime flags that the hub owns (SEC-C-007).
- **CAG-005.** The daemon must supervise each runtime process. If a process stops, the daemon restarts it with exponential backoff and reports the event to the hub.
- **CAG-006.** The daemon must send the health and metrics of each runtime to the hub every 15 seconds. These are: state, loaded copies, requests in progress, queue depth, tokens per second and memory used. The contract of task L1-3 says if they are a member of the push batch or a report of the work route.
- **CAG-007.** The daemon logic (work validation, flag policy, backoff, cache choice) must be in `daemon-core`, with no I/O, so that tests can run it.
- **CAG-008.** The daemon can install a runtime only from the release sources in its configuration. It must verify each download.
- **CAG-009.** Model work can write only to the folders of the daemon: the runtimes, the model cache and its state. It must change nothing else on the machine.

### 3.4 Runtime choice

No runtime choice is settled (C1). The table below is planning context from the research of Section 14. A row becomes the default of a node only when its combination is validated on that node (CMP-006), after the operator gave the hardware (OD-C1).

| Hardware | Default runtime | Variant format | Also |
| --- | --- | --- | --- |
| Apple silicon | MLX-LM server | MLX | llama-server (Metal) for GGUF variants |
| NVIDIA, model fits in GPU memory | vLLM | Safetensors, AWQ, GPTQ, FP8 | llama-server (CUDA) for GGUF variants |
| NVIDIA, model needs offload | llama-server (CUDA) | GGUF | — |
| AMD with a usable ROCm verdict | llama-server (HIP) | GGUF | vLLM (ROCm) when the operator selects it |
| Other GPU | llama-server (Vulkan or SYCL) | GGUF | — |
| CPU only | llama-server (CPU) | GGUF | — |
| NVIDIA with a large system memory, mixture-of-experts model | KTransformers | Its own CPU format | Only when the operator selects it |

- **RTC-001.** The runtime choice must be a pure function of the capabilities (Section 3.1), the variant format and the validated combinations. The operator can override it for each node.
- **RTC-002.** A node can run more than one model server, for example MLX-LM and llama-server on one Mac.
- **RTC-003.** vLLM reserves a fixed share of GPU memory. The daemon must run one vLLM process for each GPU and set the share from the device policy.
- **RTC-004.** For a runtime that cannot unload a model (vLLM, KTransformers), the daemon must stop and start the process to change the model.
- **RTC-005.** llama-server must run in router mode, so that the daemon can load and unload GGUF models without a restart.
- **RTC-006.** Each model server must listen on the loopback interface only (SEC-C-001).
- **RTC-007.** The hub must keep the list of the combinations of variant, runtime and node with the state of each (CMP-006). The compatibility of a model with a runtime must be a record, not an assumption.

## 4. Model library and pulls

The library is the list of models that the operator uses. A pull puts a variant of a model on a node, as `ollama pull` does.

### 4.1 Library

- **LIBM-001.** The library must keep, for each model: the name, the family, the parameter count, the context length, the capability tags (LIBM-008), the licence and the source repositories. Version 0.2: the capabilities chat, tools, vision, embeddings and reasoning only.
- **LIBM-002.** The library must keep, for each variant: the model, the format, the quantisation, the file list with the size and the SHA-256 value of each file, and the source repository.
- **LIBM-003.** The source of a variant must be a Hugging Face repository in the approved list. The default list is `unsloth` and `mlx-community`. Only a person adds an organisation: no API key and no agent (R-343). A hub setting says how the model publisher gets onto the list. `base_model` (the default, R-343): when a person adds a model from a repository in the list, the organisation of its base model joins the list. When an API key or an agent adds the model, the organisation stays out, and the audit entry says so. `by_hand`: only the operator adds an organisation.
- **LIBM-004.** The operator adds a model by a search of the approved organisations or by a repository name. The hub reads the file list and the metadata from the repository.
- **LIBM-005.** The hub must read the capabilities, the context length and the layer shape from the model files (GGUF metadata or `config.json`). It must not ask the operator for values that the files give.
- **LIBM-006.** The model name and the variant use the form `name:tag`, for example `qwen3.8-27b:q4_k_m`. This is the Ollama form.
- **LIBM-007.** The operator can give an alias to a model, for example `coder` or `fast`. A request can use an alias in place of a model name.
- **LIBM-008.** The capability tags of the catalogue are these (C1, checked there against the task catalogue of Hugging Face). A subtype is a tag, not a serving layer.

  | Family | Tags |
  | --- | --- |
  | Text | chat, tools (R-343), coding, reasoning, translation, summarization, text classification, structured extraction and entity tagging (token classification) |
  | Image | generation, editing, upscaling, image classification |
  | Video | generation, editing, understanding, video classification |
  | Audio and music | music and sound-effects generation, audio generation, audio understanding, audio classification, audio-to-audio transformation |
  | Speech recognition | transcription, spoken translation |
  | Speech generation | text-to-speech, conversational voice |
  | Vision and documents | image understanding, OCR, document-field extraction, table and document question answering, visual document retrieval, object detection, image segmentation and background masks, depth estimation, keypoint and pose detection |
  | Search | embeddings, reranking |
  | Tabular | classification, regression |
  | Reinforcement learning | policies, as a tag of the catalogue only. This plans no training infrastructure. |
  | Later | 3D: object, mesh and scene generation |

- **LIBM-009.** A tag says what a model can do. It is not evidence that a runtime of Anima runs the model, and it selects no runtime and no dependency (CMP-006, CMP-007). Non-text generation can need a job with progress and a result file. Speech can need an audio or real-time contract. Search needs an embedding and a reranking contract. Do not assume that a text stream covers them.
- **LIBM-010.** A model with image understanding serves the extraction of the engine ([E0-5](../work-items/engine/E0-5.md)) and the Wardrobe and Library extensions through the same pulls, the same runtimes and the same model address. Do not build a model stack for one extension. Class A documents stay on the client ([XP-09](../work-items/extensions/XP-09.md)). The permission for a hosted model ([OD-E4](../work-items/decisions/OD-E4.md)) is not given here.

### 4.1.1 The search of Hugging Face (R-746, task L1-NEW-browse)

This section gives the rules of the search of LIBM-004. The fields are in K1 (`modelHubSearch`, `featuredModelRepositories`, `modelHubCommunitySearch`, `setModelHubCommunitySearch`).

- **The connection.** The hub makes the read, not the client and not a daemon. HTTPS only, to the fixed origin `https://huggingface.co`, path `/api/models`, with a client of its own (not the client of the repository read, which follows redirects). The hub builds the query with a URL encoder: `author` (one organisation, none for `COMMUNITY`), `search` (when the text is not empty), `sort`, `direction=-1`, `limit=100`, and `expand[]` for `downloads`, `likes`, `tags`, `pipeline_tag`, `createdAt`, `private` and `trendingScore`. The sort is always descending. The map of the sort: `DOWNLOADS` to `downloads` (the last 30 days), `LIKES` to `likes`, `TRENDING` to `trendingScore`, `NEWEST` to `createdAt`. The hub follows no redirect: a 3xx answer is a failure (UNAVAILABLE). It uses no proxy and accepts no `http`. It checks the certificate with the root certificates of the system. It sends the fixed User-Agent `Anima-hub/<version>`, with no host name. The connect timeout is 5 seconds and the whole read 10 seconds. It reads at most 2 MiB of an answer and at most 100 entries; a longer answer is a failure (UNAVAILABLE), not a cut list.
- **No token.** The hub sends no `Authorization` header and no cookie. This version has no token setting. A later token setting needs its own ruling; it is never logged and never returned (LOG-007).
- **What leaves the hub.** The search text, the organisation names, the sort, the User-Agent and the public address of the hub go to Hugging Face. Nothing else: no device, no user. The hub logs no search text and no answer (LOG-007). A search is a read: it writes no audit entry. It is open to a read key and to an agent (the MCP tool `anima_model_search` has read access), so such a caller can send search text to Hugging Face; this is on purpose, as the text is only a search. Before a person turns the community search on, the page says that the search text goes to Hugging Face.
- **The text.** `text` is 0 to 80 Unicode characters after the trim, with no control character; otherwise VALIDATION on `text`. `first` is 1 to 50; otherwise VALIDATION on `first`. The hub always asks for 100 entries and gives the first `first` of them.
- **The scope.** `APPROVED` (the default) makes one read for each approved organisation (LIBM-003), at most 8: `unsloth` and `mlx-community` first when they are approved, then the others in name order. `organisationsLeftOut` counts the rest; it is 0 for `COMMUNITY`. The reads go one after the other, at most 2 at the same time. The hub merges the lists by the field of the sort, largest first, and then by `id`. If one read fails, the whole search fails, and the hub keeps no part of it. `COMMUNITY` makes one read with no `author`. It is refused (VALIDATION on `scope`) while the hub setting `modelHubCommunitySearch` is off. The setting is on by default (R-751, migration 1053; it was off under R-746). Only a person turns it on or off: `setModelHubCommunitySearch` is on the D-23 list of `crates/hub/src/fleet/access/guard/refused.rs`, and the hub refuses it to an agent. The change writes an audit entry (action Update, target the setting `compute.library`) and its event in one transaction.
- **The limits.** The hub makes at most 60 reads of Hugging Face in each minute, for all callers together; an `APPROVED` search counts one read for each organisation that it reads, so it can count up to 8. One caller (one operator, with each of its tokens and API keys together) makes at most 10 searches in each minute. The hub builds one HTTP client for the process, at the first search. The hub keeps each answer in memory for 10 minutes, at most 200 answers. The key of an answer is the scope, the ordered list of the organisations, the sort and the trimmed text in Unicode lower case. A kept answer does not count against a limit. When a limit is reached, the hub gives the kept answer if it has one, otherwise UNAVAILABLE. The memory is lost at a restart. `readAt` is the time of the read of the kept answer. The hub sets `approved` and `featured` again at each request; they do not come from the kept answer.
- **The answer is data (MCP-008).** The hub keeps an entry only if its `id` passes the naming rule of `addLibraryModel` and it is not private. It drops an entry whose tags name none of GGUF, MLX and safetensors (an empty upload). `baseModel` must pass the same naming rule, or it is null. `task` and `licence` must match `[a-z0-9._-]{1,64}`, or they are null. The client shows each value as text, never as HTML or a link that the answer makes. The MCP tool marks the result as data from outside.
- **Open point.** Two equal searches that miss the memory at the same time each make their reads and each count against the limits; the hub does not join them. This costs only limit, not correctness.
- **The featured list.** A short list of repositories of the default approved organisations, written in the hub program by Anima. It is not copied from another product. A change of the list comes with a release of the hub. The hub reads no network for it.
- **What the search does not change.** A result is only a name. To use it, the operator adds it with `addLibraryModel` (LIBM-004). Since R-751, a repository of an organisation that is not approved (not trusted) is added only when a person confirms it (`confirmUntrusted`); see 4.1.2. Then the pull of L1-7 takes a variant (PULL-001), with the fit of `modelFits` (FIT-001).

### 4.1.2 Open model sources (R-751, task L1-NEW-open)

This section changes R-342 and SEC-C-009 for the sources of models. The fields are in K1 (`addLibraryModel` with `confirmUntrusted`, `approvedModelSources`, `ModelHubRepository.approved`).

- **The trusted list.** `approvedModelSources` (LIBM-003) is now the trusted list: a repository of one of its organisations is added with no confirm, as before. It is no longer a limit on what can be added.
- **Each other organisation.** A repository of any other organisation on Hugging Face can be added, by name or from the community search, when a person confirms it. The client shows a step that says the organisation is not trusted, that no one checked its files and that a model file can harm the machine that loads it; only then does it send `confirmUntrusted: true`. With `confirmUntrusted` false, the hub refuses such a repository (VALIDATION on `repository`) before it reads anything.
- **Only a person confirms.** `confirmUntrusted: true` from an API key or an agent is FORBIDDEN. The MCP tools have no add, so an agent cannot add a repository that is not trusted. The command `anima model add --untrusted` is the confirm of the person at the command line.
- **No widening from an untrusted card.** The card of a repository that is not trusted never names the publisher: the model gets no publisher, and `modelPublisherApproval` BASE_MODEL adds nothing to the trusted list. A repository off the list can never put an organisation on it.
- **The audit.** The add of a repository that is not trusted writes the audit entry of LIBM-004 with `untrusted: true` and says that a person confirmed it.
- **The community search** is on by default (Section 4.1.1). A person can turn it off.
- **The machine.** The setting `organisations` of `model-work.json` (K11 Section 10.1) has no default list now: with no list, the daemon takes a pull from each organisation. A list that the owner of the machine writes is stricter, and the daemon then refuses a pull from an organisation off that list (`source_not_permitted`). The hub cannot write the file.
- **What stays.** A pull names a revision of 40 hex digits, and the daemon checks the SHA-256 of each file against the value of the hub (PULL-005), and the file list of K11 Section 2.2. The browse looks at `unsloth` first.
- **Open point.** The confirm is a step of the client and a flag of the command; the hub cannot prove that a person read the warning, only that the token is a person's. A login token in the hands of a script can confirm. This is the reading of the session that records the ruling, the most careful one; the operator can widen it (for example to API keys) with a further ruling.

### 4.2 Pull

- **PULL-001.** The operator can pull a model to a node from the hub API, from the command `anima model pull` and from its MCP tool (CMD-030). The Models page (CUI-001) and the Ollama pull API (Section 6.4) follow. Version 0.2: the Models page, the Ollama pull API and the hub GraphQL API.
- **PULL-002.** If the operator does not select a variant, the hub must select one, and must show which. The variant must match the format of the runtime choice (RTC-001), and the fit estimate must pass (Section 5.1). The hub prefers the highest quality that fits (OD-C10, R-165).
- **PULL-003.** If no variant fits a node, the hub must show the reason: the memory or the disk space that is missing.
- **PULL-004.** The daemon must download the files directly from the source repository to its model cache. The files do not go through the hub.
- **PULL-005.** The daemon must verify each file against the SHA-256 value in the library before it uses the file.
- **PULL-006.** A pull must continue after an interruption from the last complete file part.
- **PULL-007.** The command and the client must show the progress of each pull: bytes, speed and the time to completion.
- **PULL-008.** The daemon must keep the model cache within the disk share of the device policy. It must ask the hub before it removes a copy to make space.
- **PULL-009.** The operator can delete a copy from a node.
- **PULL-010.** A gated repository needs a Hugging Face token. The hub must keep the token as SEC-C-003 says and give it to the daemon only for that pull. No command output and no MCP tool gives the token (MCP-004).
- **PULL-011.** After a pull, the copy is downloaded and not validated. The validation of CMP-006 is a separate step: the daemon loads the copy on the runtime, a fixed request gets an answer, and the hub records the result for this node.
- **PULL-012.** The operator can add a model that is already on a node from Ollama, Unsloth or the Hugging Face cache to the library, with no second download (R-443). The daemon finds these models in the fixed folders of each tool, reads their file names, sizes and metadata, and reports them to the hub as models found. It never runs a file from such a folder and never writes to it. It uses such a file where it is (OD-C28, as Unsloth Studio does).

## 5. Placement

### 5.1 Fit estimate

- **FIT-001.** The fit estimate must be a pure function. Its inputs are the weight bytes, the KV bytes for each token, the context length, the fixed overhead for each device and the usable memory.
- **FIT-002.** KV bytes for each token are: 2 × layers × KV heads × head dimension × bytes for each element. The model files give these values.
- **FIT-003.** The fixed overhead for each runtime and backend must be a configuration value. Measurements replace the default values.
- **FIT-004.** If the model does not fit at the requested context, the estimate must give the largest context that fits. The context is rounded down to a multiple of 256.
- **FIT-005.** The fit estimate must give a verdict with a reason for each variant and each node. A GPU on a node is not evidence that a model fits (C1). The usable memory is the value of CAP-001 and CAP-005.

### 5.2 Single-node offload

This section is phase C3 ([C3](../work-items/compute/C3.md), tier 3a). See C3-MAG and C3-SERVE in Section 12.4 and the proposed work in Section 12.6.

Moving part of a model to system memory on one node is often faster than splitting it across machines. This idea comes from the Unsloth offload planner.

- **FIT-010.** If a model does not fit in the GPU memory of a node, the placement can move weights to system memory. It must never move the KV cache.
- **FIT-011.** The placement must rank offload choices by estimated milliseconds for each token, not by percent.
- **FIT-012.** If the model fits without offload, the placement must not offload.

### 5.3 Loading, unloading and memory

This section is phase C2 ([C2](../work-items/compute/C2.md), scope of 2026-11-07). Version 0.2 had FIT-020 to FIT-022 only: the hub loads on "the best node", unloads the least recently used copy, and unloads after 15 minutes, with "never" as the pin.

- **FIT-020.** A request can name a model that has no loaded copy. Then a compatible copy must load before the generation starts. The node is the node that the caller named (RTR-014) or the node of RTR-030. Anima must not select a different model.
- **FIT-021.** To make room for a load, a node can unload only loaded copies that are idle, the least recently used first. It must never unload a copy that has active work, never stop active work, and never delete a downloaded copy to free memory of a runtime. An unload frees the memory of the runtime and keeps the files.
- **FIT-022.** The idle time before an unload must be a setting, and the operator can set it for each model. There is no one fixed time for all models. 15 minutes is the proposed first value of the setting.
- **FIT-023.** The operator can pin a model. A pin is the wish to keep the model loaded. It is not a reservation: an idle pinned model can give its memory to a request that needs it. The node must remember that the pinned model was loaded, and must load it again after the other work is done and the memory permits. The return must not make a loop of loads and must not hold back a request that waits.
- **FIT-024.** Each node must count its memory reservations: the loaded copies, the loads in progress and the active requests. A new load must not start if the reservations with it are more than the usable memory.
- **FIT-025.** The hub and the model address must keep these states of a copy apart: downloaded, loading, loaded and ready, and active.
- **FIT-026.** When a model cannot load now, the answer must say which case applies: the memory is in use at this time, or the model is too large for this runtime and this hardware. In the first case the caller selects the behaviour: wait until a deadline, or fail at once (RTR-031). In the second case the request is refused with the reason. A machine that the caller named is never replaced.

Design work that the contract of task L1-15 must settle before the build: the unit of a pin (model, variant or copy), the rule for the return of a pinned model and its fairness, the limit of the queue, the names of the fields of the wait policy and their default limits, and what a timeout and a cancellation clean up. They are design outputs. One of them is a decision of the operator only if it changes a requirement of this section.

## 6. The model address

R-465 (operator, 2026-11-23) decided OD-AI1 of [ai-direction.md](../proposals/ai-direction.md): the model gateway owns the model address on each computer, the list of models and the record of use. RTR-001 to RTR-042 are in Section 4.15 of [extensions-plan.md](extensions-plan.md) ("The model address on each computer"), with their numbers and their text. This plan owns the machines: the runtimes, the pulls and the placement. The tasks that build the model address stay in Section 12.4 (L1-9 to L1-18), and the contract is `contracts/compute/model-request.md` (task L1-10, R-466).

## 7. Model selection for a job

The operator or the caller selects the model for each job. The hub gives the facts that they need.

- **SEL-001.** The Models page must show, for each model: the capability tags, the context length, the size, the nodes that have a copy, the state of each copy and the measured tokens per second. The page is later delivery (Section 11).
- **SEL-002.** The operator can sort and filter the models by capability, size, speed and node.
- **SEL-003.** The operator can point an alias at a different model at any time. Tools that use the alias then use the new model without a change.
- **SEL-004.** Anima must not choose a model for a request. Automatic model choice is out of scope for this version.
- **SEL-005.** The command `anima model list` and its MCP tool must give the facts of SEL-001 before the page exists (CMD-030).

### Extension requests

Version 0.8 links the [package proposal](extensions-plan.md#282-packages-and-resources) to SEL-001 to SEL-005.
For example, a reading app can request optional summaries. It declares the capability, minimum context and permitted data destinations.
The operator chooses the model or alias in Models. Show the eligible copy, fit and destination before use.
Recheck the grant and data class when an alias changes. A change of destination can require new consent.
An owned node, an eligible rented node and a cloud API have different access and cost rules.
Use Section 6 for the request and usage record. If no permitted route exists, the reading list still opens.
This example does not enable a new route, automatic selection or rental.

[Meetings (EXT-M04)](extensions-plan.md#56-module-delivery) can start with an imported transcript.
A live speech request depends on an eligible route for that input. Test that a missing route leaves transcript review usable.

## 8. Chat page

The Chat page is later delivery (task L1-21). It is the Chat mode of the Code page (Section 8.0, R-538). It is not a condition for the acceptance of C1 or C2.

**Direction (R-196, operator, 2026-11-18, first-hand; OD-AXT18 of [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md)): "no, build a full chat page; Open WebUI is a rival."** The Chat page becomes a full chat page, and Open WebUI is a rival, not a tool extension. CHAT-001 to CHAT-007 stay as R-165 approved them. Section 8.1 proposes the requirements of the full chat page. The three [NEEDS CLARIFICATION] markers of the first version of this note (the scope; L1-21 or tasks of its own; the storage before the vault) are now Section 8.1, OD-C13 and OD-C12.

### 8.0 Chat mode of the Code page (R-538)

**Direction (R-538, operator, 2026-11-28, first-hand): "a chat and a code /work mode like claude code".** The Chat page is not a page of its own. The Code page gets a switch with two modes, Chat and Code. Section 8.1 below keeps its requirements, and this section says how each one is built. Where this section and Section 8.1 differ, this section applies.

| | Chat mode | Code mode |
| --- | --- | --- |
| Sends a message to | A model, through the model address of the computer (RTR-001); cloud models when the model gateway exists | An agent thread on a machine (the TH tasks of [agent-threads.md](../proposals/agent-threads.md)) |
| Needs | A validated model (L1-8, L1-11) | A machine and a project |
| Tools | None until CH15; then the tools of Section 8.1.12 with their grants | The tools of the agent, with the approvals of Code |
| Keeps the conversation | On the client device (CHAT-006), sealed on the hub in stage 2 | As Code keeps a thread now |

The two modes share one copy of each of these parts of the client (`apps/client/src/lib/code/`): the composer (the editor, the attachments, the mentions, the saved items and the picker), the thread view and its safe render, the list of conversations, the model picker and the approval cards. A part that Chat mode needs and Code does not have is added to that shared part, not copied. Chat mode adds only: the connection to the model address, the local store of conversations (CH1), edit and regenerate (CH3), and in stage 2 the retrieval (CH9) and the sealed store and shares (CH10, CH11).

CH22 (operator, 2026-12-16). When the desktop first lists models, it can register the enrolled computer
for the selected hub without a separate command. It uses the first-use rule of [the model request contract](../../contracts/compute/model-request.md#3-the-credentials-rtr-004).
This applies to all validated models. It never replaces or restores access. The CLI option is
`anima model address register --device <id> --first-use`. No MCP tool can issue credentials (CMD-030).

The effect on the tasks of Section 12.5: CH1 to CH7 and CH12 change the shared parts of Code where these exist (see the column "Content" of each row), and CH12 compares against the mockup of the Code page. L1-21 is Chat mode, and it still waits for L1-11: a chat needs a model that answers.

CH21 (operator, 2026-12-16). Always show the desktop mode switch. If the local model address fails, show the signed-in hub catalogue for reference. Only the model address can enable Send. For CHAT-028, each conversation offers the model a read-only OpenUI card or table by default. Render literal text in these components. Keep safe Markdown for other replies. This client change uses the existing model list and send operations (CMD-030).

### 8.1 Full chat page (approved, R-537)

State: approved by R-537 (operator, 2026-11-28, OD-C31 (a)); proposed 2026-11-18. R-197 (2026-11-18) decides OD-C12 to OD-C20, and the text below follows those decisions; R-197 does not approve the requirements. It extends CHAT-001 to CHAT-007 and changes none of them.

**Benchmark.** The benchmark is the public feature page of Open WebUI (docs.openwebui.com/features, read 2026-11-18): conversations with any model and a switch of the model in a conversation, two models side by side, attached documents and images, document retrieval with knowledge bases, web search, code execution, memory across conversations, folders, voice and video, image generation, scheduled prompts, saved prompts with variables, model presets ("a configuration wrapper" with a system prompt, tools, knowledge and parameters), notes, channels for a team, tools through Python, MCP and OpenAPI, multi-user accounts with roles, groups and access for each model, single sign-on, usage dashboards and a model arena. Open WebUI is multi-user and serves many providers. Anima.ing takes the part that fits the model service: a private chat for the operator (and later the members of a hub) with the models of the operator's own nodes, through the model address of each computer (RTR-001). The models of the operator's own nodes are the default. When the model gateway exists, the cloud models of the gateway are also available, with a label (OD-C14, R-197).

**Scope.**

| Function of the benchmark | Here | Reason |
| --- | --- | --- |
| Many conversations, history, search, rename, pin, delete, export | In (CHAT-008 to CHAT-012) | The base of a full chat page |
| Models of the model address; change of model in a conversation | In (CHAT-013, CHAT-003) | RTR-001, RTR-011 |
| Cloud models of the model gateway (OpenAI, Anthropic, OpenRouter) | In, when the gateway exists (CHAT-013, CHAT-039) | OD-C14 (R-197); extensions plan Section 4.15 |
| Edit a prompt, regenerate an answer; the context length | In (CHAT-014, CHAT-015) | — |
| Attached files and images | In (CHAT-016 to CHAT-018) | Image input is in RTR-010 |
| Document retrieval (knowledge sets) | In, in stage 2 (CHAT-019, CHAT-020) | Needs `/v1/embeddings` at the model address (OD-C15, R-197) |
| Saved prompts with variables; presets | In (CHAT-021, CHAT-022) | — |
| Members with their own conversations; sharing to a member | In, after the vault and members (CHAT-023 to CHAT-025) | MBR-001 to MBR-005 of the one-click plan; OD-C16, OD-C17 (R-197) |
| Two models side by side | In, stage 1 (CHAT-038) | OD-C19 (R-197); a memory check before a second load |
| Web search, code execution, MCP and OpenAPI tools in the chat | In, stage 1, with a grant for each tool, after a security review (CHAT-040 to CHAT-045); the grants of each member in stage 2 | OD-C20 (R-197), OD-C21 (R-205). Overlap: Hermes Agent is the assistant that acts on the machines (R-196). A tool of the Chat page obeys the same click rule (CHAT-041) |
| Memory across conversations, notes, channels, scheduled prompts | Cut | Not a part of a private chat; a later proposal |
| Voice and video, image and video generation | Cut | No runtime serves them (CMP-007); ComfyUI is a later tool entry |
| Single sign-on, groups, access for each model, usage dashboards, model arena | Cut | One operator, or the roles of MBR only; the use counts of the model address are the dashboard (RTR-004) |
| Public links to a conversation | Cut | No access from outside the private network (SEC-008) |

**Stages.** Stage 1 needs no vault: the conversations stay on the client device (CHAT-006). Stage 2 needs the vault (extensions plan Section 2.4): the conversations are sealed on the hub, so that each client of the operator sees them. Members and sharing need stage 2 and the members of the one-click plan (OD-C13, R-197). Cloud models need the model gateway (extensions plan Section 4.15). Tools are in stage 1 (OD-C21, R-205): they need their security review (task CH15) first, and no vault. The grants of each member are in stage 2, because they need the members.

#### 8.1.1 Conversations

- **CHAT-008.** The Chat page must keep many conversations. A list beside the conversation must show them, newest first, with the title, the model of the last answer and the time of the last message. Pinned conversations come first.
- **CHAT-009.** A new conversation gets a title from its first prompt: the first line, cut to 60 characters. The client must not send a request to a model only to make a title. The operator can rename, pin, delete and archive a conversation. A delete asks for a confirmation and removes the conversation, its files and its index (CHAT-019) from each place that keeps them.
- **CHAT-010.** The operator can search the titles and the text of all conversations. The search must run on the client, or on a sealed index (VLT-006). It must not send text to the hub as plain text.
- **CHAT-011.** The operator can put conversations in folders. A folder has a name only. [NEEDS CLARIFICATION: folders or tags; the benchmark has folders.]
- **CHAT-012.** The operator can export one conversation, or all, as Markdown and as JSON, to a file on the client device. The JSON holds the messages, the model of each answer, the node, the time, the system prompt and the sampling values. It holds no model key. The operator can import a JSON file of this format.

#### 8.1.2 Models and messages

- **CHAT-013.** The model selector (CHAT-002) must list the models and aliases of `/v1/models` of the model address of the client computer (RTR-001, RTR-011) in the group "This network". A model with no validated copy shows its state and cannot be selected. When the model gateway exists and has a cloud upstream (MGW-007), the selector must also list its cloud models in a separate group "Cloud" (CHAT-039). A model of the model address is the default for a new conversation; a cloud model is never the default unless the operator selects it as the default (OD-C14, R-197).
- **CHAT-014.** The operator can edit a prompt and send it again, and can ask for a new answer to a prompt. The earlier answer stays as a second version of the message, and the operator can step between the versions. The conversation continues from the version that the operator sees.
- **CHAT-015.** Before a request, the client must count the tokens of the conversation against the context length of the model (RTR-012). When the conversation does not fit, the page must say so before it sends, and must offer: start a new conversation with a summary that the operator reads first, or leave out the oldest messages that the operator selects. It must never cut a conversation silently. [NEEDS CLARIFICATION: how the client counts tokens for a model with no tokenizer on the client; an estimate with a margin is the first proposal.]

#### 8.1.3 Files

- **CHAT-016.** The operator can attach files to a prompt: text and code files as text in the prompt; images only when the model has the vision tag (RTR-010, CMP-007). The client must refuse a file that is larger than the limit, and say the limit. [NEEDS CLARIFICATION: the size limit for each kind; the first proposal is 10 MB for each file and 20 files for each prompt.]
- **CHAT-017.** The client must read PDF and other document files to text on the client device, in a worker with a time limit and a memory limit, with no network access. A file that the reader cannot open shows the reason and is not sent. [NEEDS CLARIFICATION: the list of formats; the first proposal is PDF, Markdown, plain text, CSV and the code files.]
- **CHAT-018.** Attached files belong to the conversation. They have the data class of the conversation (CHAT-025). They go only to the model address, or to a cloud model after the notice of CHAT-039 (CHAT-027).

#### 8.1.4 Document retrieval (stage 2)

- **CHAT-019.** The operator can make a knowledge set: a name and a list of documents. A conversation can use one knowledge set or more. When the text of a document fits the context (CHAT-015), the client puts the whole text in the request. When it does not fit, the client uses retrieval: it splits the documents, gets the embeddings from the model address, and puts the parts that match the prompt in the request, with the name of each document. Each answer shows the documents that it used.
- **CHAT-020.** The embeddings must come only from an embedding model of the model address (`/v1/embeddings`; OD-C15, R-197). The client must never send a document to a cloud provider for embeddings. When the conversation uses a cloud model, the parts that retrieval selects go to that model in the request, as attached files do (CHAT-039). The index of a knowledge set has the data class of its documents and is kept where the conversations are kept (CHAT-025). [NEEDS CLARIFICATION: the embedding model, and the size of the parts.]

#### 8.1.5 Prompts and presets

- **CHAT-021.** The operator can save a prompt with a name, and use it in the prompt field with `/` and its name. A saved prompt can hold variables in the form `{{name}}`. The client asks for each value before it sends.
- **CHAT-022.** The operator can save a preset: a name, a model or an alias, a system prompt, the sampling values (CHAT-005) and knowledge sets (CHAT-019). A new conversation can start from a preset. A preset holds no tool and no key.

#### 8.1.6 Members and sharing (stage 2)

- **CHAT-023.** When a hub has members (MBR-001 to MBR-005 of the [one-click plan](one-click/one-click-plan.md)), each member must have conversations, files, knowledge sets, prompts and presets of their own. An owner or an admin must not be able to read the conversations of another member (OD-C16). [NEEDS CLARIFICATION: the sealed key of each member; the vault of Section 2.4 of the extensions plan has one data key for each extension.]
- **CHAT-024.** A member can share one conversation with another member of the same hub as a copy that the other member can only read. The copy holds the messages at the time of the share. The member can stop the share; the copy is then removed. A share must not make a link that works outside the hub (SEC-008; OD-C17).
- **CHAT-025.** Storage. Conversations, files, knowledge sets and their indexes, prompts and presets are Class B (extensions plan Section 2.4: "AI session text"). In stage 1 they stay on the client device only (CHAT-006, OD-C6). In stage 2 they are sealed on the hub with the data key of the chat, so that each client of the same person sees them (OD-C12). The hub must not keep them as plain text, and a backup holds them sealed.

#### 8.1.7 Privacy and the trust boundary

- **CHAT-026.** No log, metric, event, crash report or audit event must contain a prompt, an answer, a file, a title, a document name or a part of an index (SEC-C-010, LOG-007). An audit event may say that a share was made or stopped, with the two members and the time.
- **CHAT-027.** The client must send a prompt, a file and a request for embeddings to the model address of its own computer (RTR-001, RTR-005). The one exception is a conversation with a cloud model (CHAT-039). With a sign-in of the person, the desktop gives them to the program of the provider on the same computer. Else the client sends its prompts and files to the route of the model gateway on the hub (MGW-001, VPN only), and the gateway sends them to the provider. Embeddings never take that path (CHAT-020). The hub carries no request to a model of the operator's nodes (RTR-002). The client must not fetch an address that is in a prompt or in an answer, except through a granted web search tool (CHAT-043).
- **CHAT-028.** An answer is untrusted text. The client must render it as Markdown (CHAT-007) with no raw HTML, no script, no frame and no form. An image in an answer must not load from the network; it shows as a link. A link opens in the system browser after the operator clicks it, never by itself. Code in an answer is shown. The render never runs it; only the code execution tool runs code, with a grant (CHAT-042).
- **CHAT-029.** A file is untrusted. The reader of CHAT-017 runs with no access to the network, to the main web view of the client, or to Tauri commands (as WEB-007).
- **CHAT-030.** The trust boundaries are: (1) the main web view of the client, which keeps the conversations; (2) the file reader, which has no access; (3) the model address on loopback, with the model key (RTR-004); (4) the model server on the node, which sees the prompt and the files as plain text; (5) in stage 2, the hub, which keeps the sealed copy and cannot read it; (6) for a cloud model, the model gateway on the hub, which passes the text and does not keep it (MGW-012), and the provider, which sees the text as plain text under its own terms; (7) for a tool, the tool sandbox or the tool server, and the web search provider, which see the arguments of the call. The Chat page must say this in its settings and on its empty page, in one short text. Stage 1: "Your chats go from this computer to your own model servers. They stay on this computer." Stage 2: "Your chats go from this computer to your own model servers. Your hub keeps only a sealed copy." A conversation with a cloud model adds: "This chat uses a cloud model. Your messages and files go to <provider>." A conversation that uses a tool adds the tool and what it can reach (CHAT-045).

#### 8.1.8 Failure modes

- **CHAT-031.** A refusal of the model address (RTR-016) must show as an error with its fixed reason in the place of the answer, never as an answer of the model, and must offer Retry.
- **CHAT-032.** When a stream stops before its end (the node goes away, the operator stops it, a timeout), the client must keep the received text and mark it "Stopped" or "Not complete", with the reason. A load of a model shows the status of the load (RTR-039), not text in the answer.
- **CHAT-033.** When the storage of the client is full, or a write fails, the client must say so and must not lose the conversation that is open. In stage 2, a conversation that is not synced shows "Only on this device" until the hub has it.
- **CHAT-034.** When the model of a conversation is not available any more (no validated copy, the node is off), the conversation stays readable, and the selector asks for a different model.

#### 8.1.9 Interfaces (CMD-030 order)

- **CHAT-035.** Stage 1 needs no hub API for the conversations: the client talks to the model address and keeps the data on the device. The tools of stage 1 need a hub API for the grants and the audit events (CHAT-040, CHAT-045), in the order of CMD-030 (task CH16); a grant holds no text of a conversation. Cloud models use the existing routes of the model gateway (MGW-001). The commands come with stage 2, in this order: the hub API for the sealed conversations, the knowledge sets, the prompts, the presets and the shares; then `anima chat list`, `show`, `export`, `import` and `delete`; then the client. Each new root field needs its command (CMD-031). [NEEDS CLARIFICATION: the names are a suggestion for the interface review.]
- **CHAT-036.** One read-only MCP tool lists the conversations of the caller: the title and the dates (made, last message) of each, and nothing more (OD-C18, R-197). It must not give message text, files, knowledge sets, prompts or presets, and must never give a conversation of a different member. No MCP tool changes a conversation. Each call is an audit event (LOG-012 to LOG-020). It follows the order of CMD-030: the hub API (a list of titles that the client decrypts and gives, or a sealed field [NEEDS CLARIFICATION: in stage 2 the hub cannot read a sealed title; the first proposal is that the client keeps a separate title list that the person allows the hub to keep in plain text]), then `anima chat list`, then the MCP tool, then the client. Blast radius: an agent with this tool sees the titles and dates of the conversations of one person, and no text of a message. An AI agent uses the model address directly, not the Chat page.
- **CHAT-037.** The first version of the full chat page is for the desktop client and the web client on the computer of the operator. The phone clients follow the mobile plan. [NEEDS CLARIFICATION: whether the web client has a model address on its computer (RTR-001 names the desktop application or `anima`).]

#### 8.1.10 Two models side by side (stage 1)

- **CHAT-038.** The operator can send one prompt to two models and see the two answers side by side (OD-C19, R-197). The operator can select one answer to continue the conversation. Before the client asks for a second local model on a node, the hub must check that the node has the memory for both copies (the memory share of the device policy, task L1-5, and the placement facts of Section 5). When the node cannot hold both, the client must refuse to start the second load, say why, and suggest: one model at a time, a model on a different node, or a cloud model (CHAT-039). The check must not unload a model that a different request uses. [NEEDS CLARIFICATION: which hub fact gives the free memory of a node before a load; the first proposal is the placement record of Section 5.]

#### 8.1.11 Cloud models (when the model gateway exists)

- **CHAT-039.** Cloud models come only from the model gateway (extensions plan Section 4.15, OD-C14, R-197), or from a sign-in of the person on the computer that runs the desktop application (Claude, R-932; ChatGPT, R-934). For a sign-in, the desktop runs the unchanged program of the provider with no tool, never reads the sign-in, and the messages do not pass the hub. The guardrails are:
  - Each cloud model has the label "Cloud" and the name of its provider in the selector, on each answer, and in the bar of the conversation, for each conversation that has a cloud answer.
  - Before the first message of a conversation to a cloud model, the client must show a notice: the messages, the files and the retrieved parts of documents of this conversation go to the provider, out of the operator's machines. The client sends nothing until the operator confirms. The notice shows again when the provider changes.
  - The keys of the providers stay on the hub as global secrets (MGW-003, MGW-005). The client never has a provider key.
  - Local is the default (CHAT-013). A conversation that is local stays local when the operator changes nothing.
  - The use is recorded by the gateway (MGW-012), with no text. The use of a sign-in is not recorded: it counts toward the plan of the person at the provider.

#### 8.1.12 Tools in the chat (with a grant for each tool)

The Chat page can use tools (OD-C20, R-197). This overlaps with Hermes Agent, the assistant that acts on the machines (R-196; R-389: a tool extension for tasks that are not coding, which hands a coding task over to Code). The rules below are as strict as those of Hermes. Tools are in stage 1 (OD-C21, R-205). No tool task starts before the security review (task CH15).

- **CHAT-040.** The tools are: web search, code execution, and the tools of an MCP server or of an OpenAPI description that the operator adds. Each tool is off by default. The operator must grant each tool by name before a model can use it (stage 1). A grant shows what the tool can reach. Stage 2: when a hub has members, each member grants their own tools, and an owner or an admin can only make a tool unavailable for the hub, not grant it for a member. The model must be able to call a tool (a model with the tools tag) [NEEDS CLARIFICATION: the tag and its check; RTR-010 does not list tool calls yet].
- **CHAT-041.** A tool that can act on a machine (run a command, change a file, start or stop a service, call an Anima MCP tool that changes state) needs the click of the operator for each call, after the client shows the tool, the machine and the arguments. A grant does not replace the click. This is the click rule of Hermes (AXT-021, OD-AXT5 of R-196), and the Chat page must not be weaker. A read-only tool runs with its grant only. Exception (R-243, "Multiplexer Q2: automatic for all work."): the Anima MCP tool that starts routed work (ROU-001 of [jobs.md](../proposals/jobs.md)) follows its MCP state and needs no click [NEEDS CLARIFICATION: OD-ROU6].
- **CHAT-042.** Code execution must run only in an isolated sandbox: no access to the managed machines, the hub, the vault, the files of the client or the VPN, unless the operator grants that access by name for the tool. The sandbox has a time limit, a memory limit and no network by default. [NEEDS CLARIFICATION: the sandbox technology (a WebAssembly runtime in the client, a container on a node, or a different method).]
- **CHAT-043.** Web search sends only the search words to a search provider, and the answer shows each source as a link (CHAT-028). The client does not load a result page by itself; a fetch of a page is a separate call of the tool. [NEEDS CLARIFICATION: the search provider (a self-hosted search on a node, or an external API with its key on the hub as a global secret).]
- **CHAT-044.** An MCP or OpenAPI tool is a server that the operator adds by address. Its key, when it has one, stays on the hub as a global secret. [NEEDS CLARIFICATION: whether the Chat page reuses the MCP tools and the grants of Hermes Agent, so that one grant serves both, or keeps grants of its own.]
- **CHAT-045.** Each tool call is shown in the conversation (the tool, the arguments, the result, the state) and is an audit event (LOG-012 to LOG-020) with the tool, the member, the machine, the time and the result state, but not the text of the arguments or of the result (CHAT-026). The output of a tool is untrusted: it is rendered as CHAT-028 says, and an instruction in it does not change a grant or skip a click (CHAT-041).

**Mockup.** [mockup/chat-full/index.html](../mockup/chat-full/index.html) (state Proposed, PLN-019).

## 9. Security

The operator can tighten model work at each machine with settings that the hub cannot write: the sandbox of a runtime, the second check of the Hugging Face hash and the lowest age of a commit, the list of approved organisations, and the model work types that an API key may ask for (R-346, R-339, R-342, R-326; `contracts/compute/model-work.md` Section 10).

Most runtimes have no authentication by default. Some listen on all interfaces. Thus Anima must put each runtime behind its own controls.

- **SEC-C-001.** Each runtime and model server must listen on the loopback interface only. The daemon must check this after each start.
- **SEC-C-002.** A compute node must open no network port for a model request. A request from a different device must come through the private network of the hub (CMP-003) to a loopback port of the node, and only when the node is permitted (CMP-002). The node must refuse a request that the hub did not permit for that caller. Task L1-12 proves the path, and the contract of task L1-13 gives the proof that a caller sends. The pattern is the path of HMD-048 and HMD-049: the computer holds the list of what it opens, and the hub cannot change that list. Version 0.2: the daemon listens only on the VPN address of the node and accepts only requests with a token of the hub.
- **SEC-C-003.** The hub must keep the model key and the Hugging Face token in the key vault of [E0-6](../work-items/engine/E0-6.md), which owns their storage, their distribution and the life of a cached copy (C1). The daemon token stays where K8 puts it; the three are separate credentials. Version 0.2: the hub keeps the router API keys, the node tokens and the Hugging Face token with the credentials domain (SEC-003).
- **SEC-C-004.** A hub on the link needs no ACL change for Level 1. For a hub on the VPN, the ACLs must permit only the model traffic that Section 6 needs and the compute nodes to the Hugging Face hosts, and each ACL change needs the operator's confirmation (VPS-005); Level 1 does not build this: it builds the path for the link only (OD-C11, R-165). In Level 2, each stage reaches only the next stage of its ring. Version 0.2: the ACLs permit the hub to each daemon port, with the tag `tag:compute`.
- **SEC-C-005.** Raw RPC must listen only on loopback. Only the authenticated, encrypted transport may bind the private site address. Both devices must authorize each other. The daemon must refuse a llama.cpp build that a published advisory covers, for example CVE-2026-34159 (builds up to b7991).
- **SEC-C-006.** In Level 2, the wire of each ring must use a key that the hub makes when it forms the ring.
- **SEC-C-007.** The hub owns these runtime flags: model path, host, port, API key, parallel slots and remote code. The daemon must refuse them from any other source. This follows GW-012 and GW-013.
- **SEC-C-008.** No runtime must load remote code from a model repository (`trust_remote_code` or the same in a different runtime).
- **SEC-C-009.** Model files come from a repository of a trusted organisation (LIBM-003), or from a repository of another organisation that a person confirmed (R-751, Section 4.1.2), always at a pinned revision with SHA-256 verification (PULL-005). The GGUF parsers have known faults, so the confirm step says that a model file can harm the machine that loads it.
- **SEC-C-010.** No log, metric or event must contain a prompt, an output, an image or a hidden state (LOG-007).
- **SEC-C-011.** Do not use a remote access function of a runtime, for example LM Studio LM Link or a Cloudflare tunnel. SEC-008 applies.
- **SEC-C-012.** Work on the model work of the daemon, the model key, the path of a request between devices, the ACLs and the ring keys has the security tag. The security reviewer must accept it (AGT-004).

R-879 brings forward SEC-C-005 for a two-device experiment. SEC-C-006 remains parked.

### 9.1 The model launcher (task L1-6c)

Planning context: the design of task L1-6c. R-327 and R-347 give the direction; R-479 and
R-480 decide points (2) and (3) of the task row. The contract text is
[model-work.md](../../contracts/compute/model-work.md) version 0.5, Sections 5, 9 and 9.1.

**Why.** Ubuntu 24.04 and later (and its family) set `kernel.apparmor_restrict_unprivileged_userns=1`. A process
with no AppArmor profile that makes a user namespace gets no capability in it. The launcher of Section 9 of the
contract needs `CAP_SYS_ADMIN` in its own user namespace to make the cgroup namespace of a server, so each start
fails with `containment_failed` and `userns_denied`. AppArmor gives the capability back only to a program whose
profile has the rule `userns`. A profile attaches to a path, so that path must be one that the daemon user cannot
write: a root-owned launcher.

**Where the launcher is used.** On Linux, when AppArmor is on (`/sys/module/apparmor/parameters/enabled` is `Y`)
and the restriction is on (`/proc/sys/kernel/apparmor_restrict_unprivileged_userns` is `1`). Elsewhere the daemon
program stays the launcher (`__model-launch`), as now, and the signed list does not apply (R-347).

**The program.** A separate small program, `anima-model-launcher` (crate `crates/model-launcher`, Linux only), not
the daemon program: the program that a root path holds must be small enough for its own security review (point
(4)). It has no network, no configuration file, no async runtime and no log. It takes two arguments, the path of
the signed list and the path of its signature, then the arguments of `__model-launch`. It does the steps of
`__model-launch` in the same order, with the same exit codes, and one more step before it makes the namespaces:

1. It opens the runtime program with `O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK`, and refuses a file that is not a regular file.
2. It reads the list and the signature (each with a size cap), checks the signature with the public key that is built
   into it (the updater key, R-479), and requires the trusted comment to name the file
   `runtime-list.json` and the sequence of the list.
3. It computes the SHA-256 of the open program file and requires one entry of the list with that value, the
   operating system `linux` and the architecture of the launcher. Else it exits with code 125 (`runtime_not_signed`).
4. It makes the namespaces, then runs the open file through `/proc/self/fd/<n>`, not the path, so the file that runs
   is the file that it hashed (the path cannot be changed between the check and the start). The kernel opens that
   path at the start of `exec`, before it closes the descriptor (`O_CLOEXEC`).

`anima-model-launcher --protocol` writes one line, `anima-model-launcher <n>`, and exits 0. The daemon compares `n`
with its own protocol number.

**The profile.** `/etc/apparmor.d/anima-model-launcher`, root-owned, mode 0644. It holds two profiles:

- `anima-model-launcher`, attached to the launcher path, `flags=(unconfined)`, with the rule `userns,` and the rule
  `/** px -> anima-model-runtime,`: each program that the launcher starts goes to the second profile.
- `anima-model-runtime`, `flags=(unconfined)`, with no `userns` rule. Thus the runtime itself cannot make a user
  namespace with capabilities, even when its files were changed after the check. The runtime runs as a user that
  is not 0 in its user namespace, so it has no capability there after `exec`.

The daemon renders the text (a pure function, with the launcher path as its one input) and checks it with
`apparmor_parser -Q` before it installs it.

**The paths.** The launcher is `/usr/local/libexec/anima/anima-model-launcher`, owner root, mode 0755, in folders that
root owns and that no other user can write. The release ships it beside the daemon program
(`daemon/linux-x86_64/anima-model-launcher`) and in the AppImage beside the daemon.

**Detection, at each start on Linux.** The daemon reads the two values above. When the launcher is used, it requires:
the launcher path is a regular file of owner root that no group or other user can write, in folders with the same
rule; `--protocol` gives its own number; the profile is loaded (`/sys/kernel/security/apparmor/profiles` lists
`anima-model-launcher`). A launcher that is not there, or a profile that is not loaded, gives `containment_failed`
with the detail `launcher_missing`; a different protocol number gives `launcher_outdated`. Before it starts the
launcher, the daemon itself checks the program against the kept list, so that a runtime that is not signed gets
`runtime_not_signed` at once; the check of the launcher is the one that holds.

**The admin step of `anima-daemon install`.** For the user unit, when the launcher is used and the launcher or the
profile is missing or outdated: the daemon prints the three fixed commands, then asks `Install the model launcher
with sudo? [y/N]`. Only `y` or `yes` runs them; each other answer installs the unit without the launcher and says
that model starts will fail with `launcher_missing`. The fixed commands, with no shell:

1. `sudo install -D -o root -g root -m 0755 <launcher beside the daemon program> /usr/local/libexec/anima/anima-model-launcher`
2. `sudo install -D -o root -g root -m 0644 <rendered profile, a private temporary file> /etc/apparmor.d/anima-model-launcher`
3. `sudo apparmor_parser -r -W /etc/apparmor.d/anima-model-launcher`

The system unit is installed by root: the same steps run with no `sudo` and no prompt, and the output names each file
(R-327, D). The desktop application runs the same three steps with `pkexec` in place of `sudo`, which shows the
dialog of the system; it builds the same fixed argument lists. No flag answers yes for a script (R-327, C): an
install by a user that is not root with no terminal installs the unit without the launcher and says so.

**`anima-daemon uninstall`.** When the profile or the launcher is installed, it asks the same way, then runs
`apparmor_parser -R /etc/apparmor.d/anima-model-launcher` and removes the profile and the launcher (and its folder when
it is empty).

**The signed list (R-480).** The repository holds `release/runtime-list.json`: `sequence` (a number that
each change makes larger) and `runtimes`, with one entry for each runtime program (`runtime`, `version`, `backend`,
`os`, `architecture`, `program`, the SHA-256 of the program file after the unpack). A change of the file is a change
of the code, with its review. The job `sign` of the release workflow signs it with the updater key (trusted comment:
`file:runtime-list.json`, `version:<sequence>`), and the job `publish` puts `runtime-list.json` and
`runtime-list.json.sig` at `https://releases.anima.ing/runtimes/`. The daemon downloads both when it starts and then
each 24 hours, with the HTTPS rules of the updater; it keeps a pair only when the signature holds and the sequence is
not lower than the kept one, in `<model-state>/runtime-list.json` and `.sig`, mode 0600. Offline it uses the kept
pair. A daemon with no kept pair refuses each start where the launcher is used with `runtime_not_signed`.

**What the design does not stop.** A list with a lower sequence that an attacker gives to the launcher directly is
not refused by the launcher, which keeps no state; it can only allow a runtime that an earlier list allowed. A file
that the daemon user changes after the check, through a different open file, cannot get the capabilities of the
launcher, because of the second profile. These two points go to the security review of point (4). The transition to the second profile from a profile with
`flags=(unconfined)` must be seen on a real machine (the human check reads `/proc/<pid>/attr/current` of the runtime);
if the kernel does not apply it, the design changes before a merge.

**Tests.** The pure parts (the decision whether the launcher is used, the rendered profile, the list and its check, the
fixed commands and the prompt) have unit tests with a scripted command runner. The launcher has integration tests
with a test key: a listed program starts, a program that is not listed exits 125, a changed list fails its signature.
The check on a machine with the restriction on is a human check.

## 10. Level 2: pooled models

Except for the two-device experiment in Section 10.2, this work is parked (tier 4, row 4.12 of the work plan). Version 0.3 did not change this section. Its words for the network (the VPN, an ACL, a site address) are the words of version 0.2.

Level 2 starts only after Level 1 is in use (CMP-004). The research found no runtime that splits one model across different runtimes. Thus Level 2 needs a small framework of Anima's own. It is a thin layer over existing runtimes, not a new inference engine.

### 10.1 Why only a pipeline split

A pipeline split gives each stage a whole block of layers. Only the hidden state of each token goes between stages. Thus each stage can use a different runtime, if all runtimes agree on a block contract. A tensor split needs data exchange in each layer, a fast link and one runtime.

| Term | Meaning |
| --- | --- |
| Block | A contiguous range of layers of one model. |
| Stage | A compute node that runs one block. |
| Coordinator | The node that holds the token embedding, the output head and the draft model. It holds no block. |
| Ring | The ordered stages and the coordinator that serve one pooled model. |
| Block contract | The interface that each stage obeys (Section 10.3). |
| Block adapter | The code that runs a block for one runtime behind the block contract. |

### 10.2 Single-site pool (llama.cpp RPC)

R-879 authorizes [the experimental pair](../research/compute/model-pool.md)
under C3-POOL. This covers automatic discovery, signed hub authorization, the experimental
placement display (RNG-004) and projected decode speed per variant and machine (FIT-005).
Pools of more than two devices remain open.

llama.cpp has one runtime with many backends. Its RPC mode sends blocks to `rpc-server` processes on other nodes. Thus a Mac, an NVIDIA PC and an AMD PC at one site can serve one GGUF model together. This needs no framework of Anima's own.

- **RNG-001.** The hub can form an RPC pool only from nodes at one site.
- **RNG-002.** The placement must budget whole layers against each device’s usable memory. Prefer local service and use measured performance under pressure (R-879).
- **RNG-003.** Each `rpc-server` must obey SEC-C-005.
- **RNG-004.** The hub must show the RPC pool as experimental. The llama.cpp project describes RPC as a proof of concept.
- **RNG-005.** A pooled model must show in `/v1/models` like any other model.

### 10.3 Cross-runtime ring (the Anima framework)

A ring across sites and runtimes uses the Shard design. The coordinator runs a small draft model that proposes several tokens. The ring checks all of them in one pass. Thus one round trip commits several tokens, and the WAN delay matters less.

The framework has four parts:

| Part | Content | Source |
| --- | --- | --- |
| Block contract | `load(model, lo, hi)`, `reset()`, `forward(hidden, start_pos)`, `crop(pos)`, and the byte layout of hidden states | The Shard `ModelRuntime` interface |
| `MlxBlock` | The block adapter for Macs. MLX-LM models keep their layers in a Python list, and the KV cache has `trim()`. | New, easy to moderate |
| `TransformersBlock` | The block adapter for CUDA, ROCm and CPU. Models accept `inputs_embeds`, and `DynamicCache.crop()` exists. | New, moderate |
| Coordinator and transport | Speculative decoding, the ring, recovery from a failed stage | The Shard project, used as a dependency |

The other runtimes keep the KV cache inside their scheduler and have no layer-range interface. An adapter for them needs a fork. Do not build one.

- **RNG-010.** Each block adapter must obey the block contract. A contract test must run against each adapter.
- **RNG-011.** Hidden states must go between stages as fp16 or bf16, in the byte layout of the block contract.
- **RNG-012.** A block adapter must refuse a model with a layer type whose KV cache it cannot crop.
- **RNG-013.** The draft model must use the same tokenizer as the ring model.
- **RNG-014.** Anima must not write a second speculative decoding engine. It uses the Shard coordinator.
- **RNG-015.** Start with dense models. Add a mixture-of-experts model only after a dense model passes Section 10.5.

### 10.4 Ring planning

- **RNG-020.** The ring planner must be a pure function. Its inputs are the model shape and, for each node, the usable memory, the time for one layer and the site. It also uses the round-trip times.
- **RNG-021.** The planner must use as few stages as possible. A node with more memory comes first, because each stage adds a network hop.
- **RNG-022.** The planner must size each block by the measured time for one layer, within the memory limit of the node.
- **RNG-023.** The planner must order the stages to make the total ring round-trip time as small as possible.
- **RNG-024.** The planner must put the coordinator at the site of most stages.
- **RNG-025.** A node that joins does not change a running ring. If a stage fails, the hub replaces it with a spare node and continues from the committed tokens.

### 10.5 Numerical conformance

Stages with different runtimes and quantised files give slightly different numbers. Thus each ring must pass a conformance test before use.

- **RNG-030.** Block test: the same hidden state goes into the same block on each runtime. The outputs must agree within a tolerance.
- **RNG-031.** Ring test: a fixed prompt set runs on the ring and on one reference node with greedy decoding. Token agreement and perplexity must be within limits.
- **RNG-032.** Phase C4 sets the tolerance and the limits from measurements (OD-C3).
- **RNG-033.** The hub must refuse a ring that fails the test.

## 11. Client pages

The Models, Chat and Compute pages are later delivery (C1 and C2: "UI later"). They are the last step of CMD-030 for each function, after the hub API, the command and the MCP tool. They are not a condition for the acceptance of C1 or C2 (Section 12.3). Their tasks are L1-19 to L1-21.

- **CUI-001.** The Models page must show the library (SEL-001), the pull controls (Section 4.2), the pull progress and the aliases.
- **CUI-002.** The Chat page must obey Section 8.
- **CUI-003.** The Compute page must show each compute node with its backends, its verdicts (CAP-002), its runtimes, its loaded copies and its policy.
- **CUI-004.** The Compute page must show that the model key exists and when it was changed. The operator can rotate it and revoke it. The client shows a new key one time only. Version 0.2: the page shows the API keys of the router, and the operator makes and revokes keys.
- **CUI-005.** The device card must show a compute badge when the device is a compute node.
- **CUI-006.** If the hub cannot place or pull a model, the client must show the reason (PULL-003).

### 11.1 Tool inventory in the client

Approved for build (operator, 2026-11-16: "we should build this as a UI piece"; ruling number to be assigned). This is step 4 of CMD-030 for the tool inventory (CAP-020 to CAP-031). The hub function, the command and the MCP tool are on `main`. This section serves row 2b of Section 4 of the work plan. It needs no change to the hub and no change to a contract: it reads `Query.capabilities` (K1).

- **CUI-010.** The Overview tab of the Device page must show a Tools section after Storage (MET-029).
- **CUI-011.** On top, the section must show one summary line as text: the number of usable tools, the number of build targets, the architecture and the operating system version. Example: "12 tools · 3 build targets · aarch64 · macOS 27.0".
- **CUI-012.** Then the section must show one row for each tool, in the groups of CAP-023 and in their order. A row gives the name of the tool and its version in the monospace font.
- **CUI-013.** A tool that is not usable must show "Not usable", the reason as text and the repair hint (CAP-024). The client must not show this state with colour alone. The hint text must be the same as the text of `anima capability list`.
- **CUI-014.** After the tools, the section must show the build targets as a list in the monospace font. A device with no build target shows no list.
- **CUI-015.** The section must show when the daemon found the inventory, as a relative time with the full time in a tooltip.
- **CUI-016.** The loading and failed states must follow the Metrics section. The placeholder must be as tall as the loaded section of a typical device, so that nothing below moves (MOT-007).
- **CUI-017.** The section must give the reason when it has no inventory. For a device with no daemon: "The daemon of this device reports its tools", with the Install daemon action of MET-019. For a device whose daemon sent no inventory: "This daemon does not report tools. Update the daemon."
- **CUI-018.** The device list must have a Tools filter in its toolbar (DEV-008), after the tag filter. The operator selects one tool or types one build target. The list then shows only the devices that have it usable (`capabilities(tool, buildTarget)`). The filter must be in the address of the page, as the other filters are.
- **CUI-019.** Text in a tool inventory comes from a device (CAP-031). The client must show it as text only, never as markup, and must cut a value that is longer than its column with the full value in a tooltip.

Rules for the build:

- The logic is in `$lib/metrics/tools/`, beside `$lib/metrics/storage/`: the GraphQL document in the client of the metrics domain, a pure function from the query result to the rows and the summary line, and the section component. The route only composes.
- The values come from the design tokens and the motion helpers (design specification Sections 5.5 and 5.7). No new token is necessary.
- The fixture for the mock hub (CON-003) must hold: a Mac with all tools, a Linux device with one tool that is not usable for each reason, a device with a daemon and no inventory, and a device with no daemon.
- The tests must test what the operator sees: the summary line, the groups, each reason with its hint, each empty state, and the filter in the address.
- The interface reviewer must measure the section in WebKit and Chromium: tokens, layout shift, reduced motion and the accessible names.
- The builder must add an entry to [need-human-testing.md](../need-human-testing.md) for the section on a real hub, in the same commit as the section.

| Task | Content | State | Commits |
| --- | --- | --- | --- |
| T1 | The fixture, the GraphQL document and the pure function for rows and summary (CUI-011 to CUI-015, CUI-019) | Not started | — |
| T2 | The Tools section on the Overview tab, with its states (CUI-010, CUI-016, CUI-017) | Not started | — |
| T3 | The Tools filter of the device list (CUI-018) | Not started | — |
| T4 | The interface review, the corrections and the entry in the human testing list | Not started | — |

## 12. Delivery

### 12.1 Phases

- **PH-C-000.** Compute work must not start before Phase 1 of the spec is accepted. Phase 1 is accepted ([handoff.md](phase-3/handoff.md)). Level 1 uses the hardware readers of the daemon of Phase 3 (CMP-005). Version 0.2: "the daemon gives its own hardware values, so Level 1 does not need the Phase 2 metrics".
- **PH-C-001.** Level 2 (C4 and later) must not start before C2 is accepted and the operator uses the model service.
- **PH-C-002.** R-165 approves Level 1. R-283 (operator, 2026-11-20) withdraws its condition of a start: the tasks of Section 12.4 can start, in their order and with the needs of each row. Version 0.5: no task of Level 1 starts until the macOS application 0.2.2 is published and the hosted live checks HT-027, HT-028, HT-029 and HT-031 have a result. The functions for AI agents and their use are built before the model service (R-132).
- **PH-C-003.** Each function of Level 1 is built in the order of CMD-030: the hub API, the `anima` command, the MCP tool, then the client. A page is later delivery.

| Phase | Level | Content | Depends on |
| --- | --- | --- | --- |
| C1 | 1 | The foundation: the hardware values, the fit estimate, the model work of the daemon, the library, the pull, the validation, the model key, the model address with the OpenAI form, image input, and a request to a different node. No page. | Spec Phase 1 (accepted), OD-C1 for the first runtime of each machine; for the request to a different node also the spike L1-12 |
| C2 | 1 | Loading on demand, the idle unload as a setting, pins, reservations, the wait policy and the status of a request, the Ollama API. No page. | C1 |
| Pages | 1 | The Compute page, the Models page and the Chat page | The function of each page |
| C3 | 1 | Single-node offload (Section 5.2). KTransformers on a large-memory node, if the operator has one. | C1 |
| C4 | 2 | Spikes and a decision record (Section 12.2). Parked. | C2 |
| C5 | 2 | Single-site pool with llama.cpp RPC (Section 10.2). Parked. | C4 go |
| C6 | 2 | Cross-runtime ring: block contract, adapters, ring planner, conformance, recovery. Parked. | C4 go |
| C7 | — | Jobs: fine-tuning with the Unsloth core library on the best node | C1 |

Version 0.2 of the rows C1 and C2: C1 held the compute daemon, the router at `ai.anima.ing` with API keys, and the Compute page; C2 held the Models page and the Chat page, and depended on OD-C7.

### 12.2 Phase C4 spikes

1. **Cross-runtime block test.** Use one dense model of 7B to 8B parameters. Put the first layers on a Mac with an MLX block and the other layers on a CUDA PC with a Transformers block. Drive them with the Shard coordinator. Compare the tokens and the perplexity with the same model on one node.
2. **Cross-site speed.** Run the same ring with the two nodes at different sites. Measure tokens per second with and without speculative decoding.
3. **RPC pool.** Run one GGUF model across two nodes at one site with llama.cpp RPC. Compare it with the best single node with offload.

- **PH-C-010.** The decision record must give the measured numbers, the conformance tolerances (RNG-032) and a go or no-go for C5 and C6.

### 12.3 Acceptance criteria

The rows C1 and C2 are the acceptance text of the work items of 2026-11-07, in the terms of this version. A page is not necessary for them. The rows C3 to C7 did not change.

| Phase | The phase is done when |
| --- | --- |
| C1 | The hub shows the decision if a machine can take a model (permitted, fits, compatible) apart from the metrics that it reuses. A Mac and a Linux PC each have a validated model. A pull that is cut continues and is verified. A runtime that stops is started again and the hub shows the event. `curl http://127.0.0.1:<port>/v1/models` with the model key, on a computer of the operator, lists both models with their nodes. A chat request to each model, with the node named and with no node named, streams a response; a request for a node that cannot serve the model is refused with the reason. A request without the key is refused. The one key works for all validated models. After a rotation the old key is refused as the contract says. A request with an image gets an answer from a model with vision. A test proves that each runtime listens on loopback only. A test proves that no prompt, output or image is in a log. |
| C2 | The idle time is a setting and a model can be pinned. An idle pinned model gives its memory to a larger request, its files stay, a copy with active work is never unloaded, and the pinned model loads again after the other work. With requests and loads at the same time, the reservations are never more than the usable memory and no other job is stopped. A caller that selected "wait until a deadline" waits, and a caller that selected "fail at once" gets the refusal; a model that is too large for the node gets a different, clear refusal. An ordinary call waits for a real result; a caller that asks for the status sees the load and the readiness; a timeout, a cancellation and a failure leave no reservation. No text that the model did not make is in an output. A return of a pinned model makes no loop of loads and holds back no request. An Ollama client lists and uses the models. An alias change takes effect for the next request. |
| C3 | A model 20 % larger than the GPU memory of a node runs on that node with offload. |
| C4 | The decision record exists (PH-C-010). |
| C5 | A model larger than any single node at one site runs across two nodes of different backends. The ACL refuses a connection to `rpc-server` from a node outside the pool. |
| C6 | A model runs on a ring with a Mac stage and a CUDA stage at different sites and passes the conformance test. When a stage stops in a request, the request completes on a spare node. |
| C7 | A fine-tune job runs on the node that the placement selects and returns an adapter file to the operator. |

Version 0.2 of the rows C1 and C2: C1 named `curl https://ai.anima.ing/v1/models` with a key; C2 named the Chat page, a fixed idle time and an unload after it.

### 12.4 Tasks of Level 1

R-165 approves the tasks, and R-283 (operator, 2026-11-20) withdraws the condition of their start (PH-C-002). The table holds the state of each task. R-165 also decided OD-C6 to OD-C11, so a cell "Needs" that names one of them is met; R-465 decided OD-AI1; R-717 decided OD-C1 (2026-12-04). A session takes one row (PLN-022). Each row that adds a hub function builds its command and its MCP tool in the same task (CMD-030), unless the row says why not. A function that the gates cannot prove gets its entry in [need-human-testing.md](../need-human-testing.md) in the commit that builds it (PLN-014).

L1-1, L1-2 and L1-4 need no open decision. L1-1 is the first task. It only reads, it needs no work route and no path between devices, and what it reports is the inspected hardware list that OD-C1 asks for.

| Task | Content | Requirements | Needs | Check | State | Commits |
| --- | --- | --- | --- | --- | --- | --- |
| C3-MAG | Choose the engine of a local load by default. Keep in-memory loads on llama.cpp and use a private Magnitude worker for eligible sparse GGUF copies that spill to disk. Check the budget, request path, validation and stop. | FIT-010 to FIT-012, FIT-024, RTC-006 | R-878 (2026-12-13). | Scripted worker and a local GGUF check. | Built, waiting for HT-430. See the [local check](../research/compute/magnitude-pilot.md). | Branch `compute/magnitude-pilot` |
| L1-1 | The hardware values of a machine: the daemon reads the memory values, the usable memory of Apple silicon, each backend with its verdict and the power state, and sends them as an optional member of the push batch of K8. The hub gives them in `capabilities`; `anima capability list` and `anima_capability_list` show them. | CAP-001 to CAP-005, CAP-032, CMP-005 | The approval of Level 1 (it permits the optional member of K8, CON-001). No open decision. | Tests with scripted readers for a Mac, an NVIDIA PC and a machine with no GPU; the mock hub has the fixture. A human check: the values of the Mac and of the Linux PC of the operator agree with what each system shows. | Built, not Done: the daemon reads the values and sends the optional K8 member `hardware`; the installed model runtimes have their own list (R-345); the hub stores the values (migration 0720, R-338) and gives `capabilities.hardware`; `anima capability list` and `anima_capability_list` show them; the tests with scripted readers pass. In `dev` through the stack `compute/l1-stack`. Open: the human check HT-121. | d35a52795 (tip of `compute/l1-1`); merge fc2ad4c5e |
| L1-2 | The fit estimate as a pure function, with its verdict and reason. | FIT-001 to FIT-005, CMP-011 | No open decision. | Unit tests against a table of known models and memory sizes, with the largest context that fits. | Done: `estimate_fit` and the overhead table are built in `crates/hub/src/fleet/compute/placement/` with the unit tests of its Check. The store, GraphQL and a command are not part of this task. In `dev` through the stack `compute/l1-stack`. | 489067c57 (tip of `compute/l1-2`); merge fc2ad4c5e |
| L1-3 | The contract of model work, `contracts/compute/model-work.md`: the work types, how the daemon asks for work and reports, the states of a copy, the report of the runtimes. It holds no secret. It uses the work route of task W1 of the builds plan if that contract exists, and says so if it does not. | CAG-002 to CAG-004, CAG-006, CAG-009, PULL-011 | OD-C9 | The security reviewer accepts it, and a ruling permits the new contract (CON-001). | Written, not Done: `contracts/compute/model-work.md` version 0.3 is in `dev`. It adds the model work types to the work route K10 (kind `model`) and the member `runtimes` to K8. R-344 (2026-11-22) accepts version 0.3 as written and gives it the number K11. Still missing: the security review SEC-C-012, which runs after the acceptance, and the closure in code (or the acceptance by the operator) of SF-298 (High), which stays Open; SF-300 is accepted by the operator | f8f9f2536 (tip of `compute/l1-3`); merge fc2ad4c5e; merges 9e39eaa50 and 34a5f12a9 (R-344, the review) |
| L1-4 | The library in the hub: models, variants, the approved sources, the capability tags, aliases; the read of the file list and the metadata from a repository. Commands `anima model add`, `list`, `show`, `alias`; the MCP tools for list and show. | LIBM-001 to LIBM-009, SEL-003, SEL-005 | No open decision. | Tests against recorded answers of a repository: the metadata, the SHA-256 values, a source that is not approved is refused. | Built, not Done: the contract changes of K1, K2 and K3 have the ruling R-343. Built: the hub part `fleet/compute/library/` (migration 1040, the reads of Hugging Face, the GraphQL roots, the setting of the publisher approval, the tag `tools`), `anima model list`, `show`, `add`, `alias`, `source list`, `source add` and `source mode` (in `crates/anima-cli/src/model_library/`), the MCP tools `anima_model_list` and `anima_model_show`, and tests against recorded answers of two public repositories. Not built: the search of the approved organisations (LIBM-004) and the read of a GGUF header for a repository with no `config.json` (LIBM-005). | 256a01028 (tip of `compute/l1-4`); merge fc2ad4c5e |
| L1-5 | The device policy: the switch, the memory share, the disk share, quiet hours, mains power, the active operator, the drain. Hub API, command, MCP tool. | CMP-002, CAP-010 to CAP-013 | OD-C8 | Tests: a machine that is off gets no model work; a policy that stops a node drains it in 60 seconds or fewer. | Built, not Done: R-335 decided the policy (2026-11-20): `mainsOnly` on by default, a value that is not reported does not stop the node, 100 percent of the usable memory and 75 percent of the free disk by default. Built: the hub domain `crates/hub/src/fleet/compute/policy/` (the policy and its defaults, the pure verdict `takes_model_work`, the pure drain state with its 60-second deadline), migration 1041, `Query.devicePolicies` and `Mutation.setDevicePolicy`, `anima compute policy show` and `set`, and the MCP tools `anima_compute_policy_list` and `anima_compute_policy_set`. `setDevicePolicy` was closed to each API key until L1-5b (key permission `DEVICE_POLICY`). The daemon side of the drain (branch compute/l1-5-drain; reviewed, SF-366 to SF-369): the pure wait `daemon_core::model_work::drain` (at most 60 seconds) and `model_drain` in the claim of the daemon; it counts no request in progress until the model address (L1-10) exists. Hub hand-out now applies R-474 in the authenticated K10 claim. It enforces the device policy and hardware-based memory and disk allowances for ordinary model work, the independent model lease limits, the mixed claim order and the hub WORK_OFF block. PostgreSQL route tests exercise these checks. At the merge of `compute/l1-6d` (2026-11-28), this hand-out replaced the hand-out of that branch; from that branch stay `jobs::enqueue` for a model item (it takes an item that is whole and refuses one that is not) and the eleventh type `copy_adopt` (L1-22, migration 0991). Local policy propagation remains undecided. The running daemon still needs the mixed claim wiring of L1-6d. The live CAP-013 drain needs the model address and router (L1-10 and L1-11), which must stop new requests and count active requests. HT-161 remains Open. | 59a537c8a (tip of `compute/l1-5`); merge 3d5ea088b into the stack; merge fc2ad4c5e; merge cda0d630c (the drain); c49a536e3 (hub hand-out and allowances) |
| L1-6 | The model work of the daemon: it asks for work, validates it, installs a runtime from a fixed source, starts and stops a model server on loopback, supervises it with backoff, and reports. The logic is in `daemon-core`. | CAG-001 to CAG-009, RTC-002 to RTC-006, SEC-C-001, SEC-C-007, SEC-C-008 | L1-3, OD-C9, OD-C1 (the first runtime of each machine) | Tests with a scripted hub and a scripted runtime: work that is not in the list is refused; a runtime that stops is started again; a test proves the loopback listener. A human check on the Mac and on the Linux PC. | Built, not Done (in `dev` through the stack `compute/l1-stack`, after the security reads). Built: the checks of the ten model types, the flag policy, the files of a copy, the settings at the machine and the actor check, the waits and counts of a restart, the loopback verdict and the folders in `daemon-core`; the claim and report through K10, `runtime_install`, `server_start`, `server_stop`, the supervision and `model_report` in the daemon. Since the security review: the tree of a server (Linux cgroup v2 through the launcher, macOS walk, identity check, sweep; R-331), `.zip` archives (R-329), `archive_rejected`, the disk reserve, the unpack on a blocking thread. Since the second read: the tables of each network namespace of the tree, fail-closed reads of the tree, the disk asked during an entry, the parent check of the launcher, a cgroup name for each start and `pids.max`, the check of the cgroup path of a record, read errors of an archive as `archive_rejected`, the root folders made part by part (SF-279 to SF-275). Not built: the claim loop in the running daemon (no switch USE-004 yet; the wiring task must call `Node::sweep` at the start, `Servers::cycle` every 15 seconds and `stop_all` at the stop, on Linux wait for L1-6c (the AppArmor profile), refresh the unit (when the unit file on disk differs from the unit that this version renders, write it again and run `install` again; from U6 of the update plan if it has the code by then, else a small check of its own; the wiring does not ship without it; the decision of the orchestrating session), and start servers from a worker of the async runtime; at the stop, SIGTERM to each server and a short grace period before `cgroup.kill` (R-340); the sweep at the start also lists the `anima-model-*` folders that have no record; if a controller is ever enabled, the daemon and the holder move to a leaf `<unit>/daemon/` first; on macOS, a check of whether launchd ends the servers; no server can start before that wiring, SF-259), the sandbox, the memory limit, the member `runtimes` of the push batch; `model_pull`, `copy_delete`, `model_load`, `model_unload`, `model_measure`, `model_drain` are refused (`type_unknown`). Open: the human checks HT-120 and HT-119; R-344 (2026-11-22) accepted the contract (K11). `model_drain` is built since (L1-5, merge cda0d630c). Since SF-298 (branch `compute/sf-298-model-files`, after the separate review): the pure checks of remote code, of the class list of vLLM and of the 64 KiB chat template, and the vLLM command line; not called yet; reviewed (one Medium, closed on re-read); human check HT-162. | 4cd4a1b07 (the last commit of `compute/l1-6`); merge 955777d47 into the stack; merge fc2ad4c5e |
| L1-6b | The child fetch process of the model work contract, Section 4: the daemon program in a fixed mode, with no token, no hub origin and no proxy, that takes its instruction as JSON on its standard input, downloads and unpacks, and gives back fixed codes and numbers. `runtime_install` uses it in place of the download in the daemon. | MET-020 (MW-P1), SEC-C-001 | L1-6; R-336 | Tests: the child has an empty environment and no token; a stall or a fault of a parser ends the child, not the daemon. L1-7 does not start before this task is Done. | Built, not Done (in `dev` after three security reads). Built: the rules are pure in `daemon-core` (`model_work/releases/fetch.rs`: the order and the reply as JSON, the hosts of each runtime, the redirect rule, the deadlines); the daemon program runs in the mode `__model-fetch`, dispatched in `main` before any async runtime and after the Linux launch check (`model/modes.rs`); the child refuses a non-empty environment, reads at most 64 KiB of JSON on its standard input, downloads with the rules of Section 4 into an unnamed file below the state folder, verifies the SHA-256, unpacks into the temporary folder that the daemon made, and writes one fixed cause word; the daemon starts it with `env_clear`, `kill_on_drop` and a total deadline, and a stall, a crash or a reply that does not read is `source_failed` (R-348); the daemon keeps the check of the program and the rename. Since the security read of `7a339859a`: the first host on the fixed list, the end of the child with the daemon (input and, on Linux, the parent-death signal), the deadline of the unpack, the check of the unpack folder (SF-316 to SF-320); since the second read: the parent-death signal set before the check of the parent, `runtime_not_configured` for a wrong unpack folder, a read again after an interrupt (SF-321 to SF-324). The wiring task must remove stale `.unpack-*` folders when the daemon starts (SF-317). Not in this task: the pull of Hugging Face, `Range`, partial files and the token (L1-7). R-406 (2026-11-22) replaces R-348: a stall, a signal, a nonzero exit or a false reply of the child is `fetch_failed`, no longer `source_failed` (reviewed: no High or Medium open, SF-379 to SF-384; human check HT-160). R-344 (2026-11-22) accepted the contract (K11). | 551b199cc (tip of `compute/l1-6b`); merge 3d5964d4d |
| L1-6c | The AppArmor profile of the model launcher (R-327): a root-owned launcher at a fixed path with a profile that allows only `userns`; the admin step of `anima-daemon install` (a sudo y/N prompt in the terminal, a pkexec dialog in the desktop application, fixed commands only; no prompt for the system unit, which is already root); detection (AppArmor on, the restriction on, a probe); the protocol check of the launcher (`launcher_missing`, `launcher_outdated`); a small `anima-daemon uninstall` that removes the profile. The launcher starts only a runtime whose SHA-256 is on a list signed by Anima (R-347). The design is Section 9.1. Where it rubs, and the open points: (1) `model-sources.json` lets the operator add a runtime source himself; such a source still installs, but its start is refused on Linux with the cause `runtime_not_signed` (a new cause of Section 5). Decided (R-347, "Only where the launcher is used (Recommended)"): it is refused only where the launcher is in use (AppArmor restricts user namespaces: the Ubuntu family); elsewhere the daemon program is the launcher and the runtime starts. The other option was to refuse it on each Linux machine. (2) Decided (R-479, "Release updater key (Recommended)"): the release workflow signs the list with the release key of `crates/updater-signature` (R-173), so the launcher builds in one public key. (3) Decided (R-480, "Fetch with update feed (Recommended)"): the daemon fetches the signed list from the release host with the updater feed, keeps the last valid copy, and passes it to the launcher; offline it uses the kept copy; a runtime newer than the kept list is refused with `runtime_not_signed` until a newer list arrives. (4) The launcher gets a separate security review of its own, because it is a root program. Decided (R-481, "Let it merge"): the built part merges into `dev` before the review; the task is not Done until the review is complete. | SEC-C-007, ROL-021 | L1-6; R-327; R-347; the operator's answer to point (1) | Tests of the detection, the rendered profile and the prompts with a scripted command runner; the human check HT-213 on an Ubuntu 24.04 computer with the restriction on (`pop-os` has none). Until this task is Done, each model start on a system of the Ubuntu family with the restriction on is refused with `containment_failed` and `userns_denied`, which is the honest result. | In progress (2026-11-23, branch `compute/l1-6c`, claim on `pop-os`): the design is Section 9.1. Built: the program and its library `crates/model-launcher` (the steps of the launch mode, now shared with the daemon, the check of the signed list, the run of the open file, `--protocol`, the profile text); `runtime_not_signed`, `launcher_missing`, `launcher_outdated` in `daemon-core`; the choice and the checks of the launcher at each start (`crates/daemon/src/model/tree/launcher.rs`); the admin step of `anima-daemon install` and `uninstall` in a terminal and for root (`crates/daemon/src/units/launcher.rs`); human check HT-213. Not built: the fetch and the keeping of the signed list; `release/runtime-list.json` and its signing and publishing in the release workflow; the launcher in the release files and the AppImage; the `pkexec` dialog of the desktop application (until then, an install from the application says that the launcher is not installed). Not done: point (4), the separate security review (R-481 lets the built part merge first). | — |
| L1-6d | The wiring of the model work into the running daemon (SF-259). The switch at the machine of USE-004: on by default, kept in the daemon folder where no job and no other user can write it, not changed by an update (K10 Section 3, SF-007), set with `anima-daemon work on` and `anima-daemon work off`; this is the machine part of W5 of [projects-and-builds-plan.md](projects-and-builds-plan.md). A `Node` made at the start of `run`; `Node::sweep` and the removal of stale `.unpack-*` folders (SF-317) before the first claim; a claim each 10 seconds while the switch is on and one each hour while it is off (K10 Section 4); no claim with the switch on through the local port of the link (K10 Section 2); `Servers::cycle` each 15 seconds; `stop_all` at the stop, with SIGTERM and a short grace period before `cgroup.kill` (R-340); servers started from a worker of the async runtime (SF-294); the refresh of the unit when the unit file on disk differs from the unit that this version renders (SF-259); on Linux, no server start without the launcher of L1-6c (`launcher_missing`). | CAG-002, CAG-003, USE-004, USE-005, CMP-002, SEC-C-001 | L1-6, L1-6b, L1-6c, L1-7, L1-22 | Tests with a scripted hub: the rhythm of the claims with the switch on and off; no claim with the switch on through the port of the link; the sweep before the first claim; `stop_all` at the stop. The human check of L1-22 on `pop-os` (Find models, Use, Remove in the application). | Testing (on Nightly, `staging` at 5003f617f, 2026-12-17) (branch `compute/l1-6d`, 2026-11-23). Built: the switch at the machine in `crates/daemon/src/work/switch.rs` (the private file `work-switch` in the daemon folder; no file is on; a file that `set` did not write, or that is not the private file of the user, is off, and the log says why) and the command `anima-daemon work on|off`; the model work of `run` in `crates/daemon/src/runtime/model_work.rs`, not for the daemon of a hosted hub: the node of the installation (the system unit when the daemon folder is `/var/lib/anima-daemon`), `Node::sweep` and the removal of each `.unpack-*` folder of `runtimes/<runtime>/` (no link followed) before the loops start; the claims at the pure `Rhythm` (each 10 seconds while on; while off, at the start, at the first tick after a change and then each hour), with the token read again from the store before each claim; the check of the servers each 15 seconds in a second task, with the servers behind an async lock, so a long pull does not stop the check and a start waits for its server with no lock held (`Servers::ready`); at the end of `run`, the halt of the two loops, which drops an item that runs, then `stop_all` (SIGTERM, 10 seconds, the end of the tree: R-340). Both loops are tasks of the async runtime (SF-294). The refresh of the unit at the start of `run` in `crates/daemon/src/units/refresh.rs`: a unit file that starts this program and is not the unit that this version renders is written again by `install` for a Linux user (its `systemctl restart` starts the new unit); for the system unit and the launch agent the log says to run `install` again, because the daemon cannot write `/etc` and a `launchctl bootout` would end the daemon before its `bootstrap`; a file that starts a different program is not changed. No claim through the local port of the link: the daemon has no such origin since R-172 (`config/origin.rs` refuses it, and an old one reaches the socket), so no code of this task is needed for it. The launcher check of Linux is the one of the start (`launcher_missing`). Tests: 3 of the switch, 1 of the command, 1 of the rhythm, 1 of the refresh, and 4 with a fake hub (`tests/it/model_wiring.rs`: one claim with the switch off and no second; the switch on by default with the token; the removal of a left install before the first claim, a link kept; the end of a server at the end, which `pop-os` skips for AppArmor). Human check HT-215. | — |
| L1-7 | The pull: the hub selects or takes the variant, the daemon downloads from the source, verifies, continues after a cut, keeps the disk share; delete a copy; the progress. Commands `anima model pull` and `anima model remove`; MCP tools. | PULL-001 to PULL-011, SEC-C-009 | L1-4, L1-6; OD-C10 for the variant that the hub selects, L1-6b (the child fetch process; R-336) | Tests with a local file server: a cut pull continues, a wrong SHA-256 value is refused, a full disk gives the reason; a file in one sub-folder is flattened into `copies/<copy>/`, and two that flatten to one name are refused (R-408). | Built, not Done (branch `compute/l1-7`, 2026-11-23). It started while HT-160 of L1-6b was open, by the operator's instruction of 2026-11-23 to continue the queue of the model service. Built in the hub: the copy record `compute.copies` and `variants.id` (migration 1042), `jobs.progress` (migration 0983), `Query.modelCopies`, `Mutation.pullModel` (the operator names the machine and the variant; the hub refuses a machine that never asked for work) and `Mutation.removeModelCopy` (a waiting pull stops and the copy goes; else a `copy_delete` after the pull ends), the state of each copy from its jobs (K11 Section 11), the progress of a running pull and its time left (PULL-007), and the audit of each request. The commands `anima model pull`, `anima model remove` and `anima model copies`, and the MCP tools `anima_model_pull`, `anima_model_remove` and `anima_model_copies`. The section Models of Hosting (HSE-013): one group for each machine, the state, the progress and the reason of each copy, Pull a model and Remove; its mockup is Frame 5 of `docs/mockup/hosting/index.html`. Built in the daemon: `model_pull` and `copy_delete` in the claim. The rules are pure in `daemon-core` (`model_work/pull.rs`: the four Hugging Face hosts, the order of the pull process, the 16 MiB parts of a resume, the answer to a `Range` request, the deadline, the partial copies and the disk check). The pull process is the daemon program in the mode `__model-pull` with an empty environment (Section 4); it checks the order again, makes the address with one path segment for each part (SF-381), writes each file flattened with `openat` and `O_NOFOLLOW`, `O_EXCL` for a new file and a check of a plain file of this user with one name for a file that an earlier pull left (R-408), continues each file from its last complete part (a 200 starts it again), stops at `sizeBytes` (`size`) and at the reserve (`limit_disk`), tries a cut file 3 times, then reads each file again from byte 0 for its size and SHA-256 (SF-357; a wrong value deletes the file, `checksum`), removes each entry of the partial folder that is not a file of the order, and moves the folder to `copies/` with a rename that replaces nothing; a link or any other entry in place of `copies/<copy>` is `limit_disk`, never a copy (security read of 905974b1d: two Medium and four Low, closed in the next commit except the report `failed` with `orphan` after the hub was not reached, which is not built: the pull ends with no report). Before the start the daemon deletes partial copies that no pull touched for 7 days, refuses a fifth one and a pull that does not fit above the reserve (`disk_share`), and gives `downloaded` for a copy that is in `copies/` already. While the pull runs it reports its progress each 15 seconds; a stop in the answer ends the pull process and reports `stopped`, and `NOT_HOLDER`, `TOKEN_REFUSED`, `WRONG_DEVICE`, `WORK_OFF` or 90 seconds with no accepted report end it with no report. `copy_delete` removes `copies/<copy>` and `partial/<copy>` relative to open folders and follows no link (Section 10). Not built: the SHA-256 state kept with each part (the daemon always reads the whole file again, which Section 7 permits); the disk share of the device policy (the daemon does not know the policy, L1-5; it checks only the reserve); the selection of a variant by the hub (PULL-002, OD-C10; the operator names it); the token of a gated repository (PULL-010: a gated pull is refused with `secret_unknown`); `secondHash` and `revisionAgeDays` (R-339: with either on, a pull is refused with `hash_mismatch` or `revision_too_new`, never done without the check); the states of the copies in the state folder and in `model_report` (Section 11; the hub derives them from the jobs); the claim loop in the running daemon (the wiring task of L1-6), so no real pull runs yet. A refusal of a model item is final, except `policy` and `switch_off`, which go back to the queue. Human check: HT-214. Step: when a vLLM release source pins a version, check the vLLM class list and the tokenizer list of `daemon-core` (`model_work/files/classes.rs`) again for that version (SF-376). | — |
| L1-8 | The validation of a combination and the runtime choice: the daemon loads a copy, a fixed request gets an answer, the hub records the result for the node; the list of combinations. Command `anima model validate`; MCP tool. | CMP-006, RTC-001, RTC-007, PULL-011 | L1-7, OD-C1 | A human check: the Mac and the Linux PC each have one validated text model. The check also does step 9f of HT-119 (operator, 2026-11-22): a model with its layers on the GPU, on an NVIDIA machine and on an AMD (ROCm) machine; the log of the runtime shows the layers on the GPU. R-385 (OD-C27): the check includes tool calling, and only a model that passes it appears in the model picker of Anima Code. The file checks of a copy (`model_work/files/code.rs`, SF-298) give `file_rejected` for each refusal that is not remote code (a chat template over 64 KiB or with no text, a JSON file that does not parse or is not an object, a file over its size cap, a name that is not a checked file) and keep `remote_code` for `auto_map`, `custom_pipelines` and each failed class check, also a missing `config.json` for a runtime with a class list (R-407; branch `compute/l1-next`). | Built, not Done (branch `compute/l1-8`, 2026-11-28; waits for [the validation of a real copy on `pop-os` and on the Mac](../need-human-testing.md)). Daemon: each `model_load` checks the files of its copy with bounded reads (SF-373, `model/load/files.rs`); `model_measure` runs the probe process (`__model-probe`, empty environment, K11 Section 4), which sends the fixed `text_short` request with the server key to a copy that is ready on its server, after the daemon checked that the listener of the port belongs to the tree of that server; only the fixed answer gives `validated`, else `probe_failed`. Hub: `Mutation.validateModelCopy` (refused when no server holds the copy ready: load it first), the copy states `validating`, `validated` and back to `downloaded`, the combinations of RTC-007 (`compute.validations`, `compute.server_runtimes`, migration 1044; `Query.modelCombinations`), and a validated copy reads as `downloaded` with `runtime_changed` when the runtime version or backend of its server changed. Commands `anima model validate` and `anima model combinations`; MCP tools `anima_model_validate` and `anima_model_combinations`. Not built: `vision_short` (refused with `member_unknown` until its fixed image is in the daemon); the runtime choice of RTC-001; the tool-calling check of R-385. Scope of the runtime evidence in K11 v0.8 Section 8. A daemon can report side-by-side releases in `installed[]`. `servers[]` names the runtime and has no release identity. A side-by-side upgrade can make the version and backend unknown to the hub and leave the earlier validation current. That human check uses one confirmed installed release of the runtime at a time, including replacement. Multi-release evidence remains Open pending CON-001 acceptance of exact release identity for the server and the measurement. | `1b3f40d52` (integration with L1-20 and TH32) |
| L1-9 | The model key: the hub makes it, keeps it in the key vault, gives it to a signed-in computer; rotate and revoke, with the change from the old key to the new key defined in the contract first. Command `anima model key`. No MCP tool: a tool must not return a secret (Section 7 of the command-line plan). | RTR-004, SEC-C-003 | The key vault of E0-6 on `main` (its contract K-E5) | Tests: the old key is refused after the time of the contract; no key is in a log or an error. | Built, not Done (branch `compute/l1-9`, 2026-11-28). R-539 decided OD-C32; the text is Section 3.1 of model-request.md. Built: the hub domain `crates/hub/src/fleet/compute/model_key/` (the operational key `model-key`, values of 32 random bytes that the hub makes, `previousEndsAt`), `Query.modelKey`, `Mutation.revealModelKey` (an operator's sign-in only, never an API key or an AI agent), `rotateModelKey` and `revokeModelKey`; `anima model key show`, `rotate` and `revoke`; no MCP tool (MCP-004); the pure rule of the model address in `crates/anima-cli/src/model_library/held_key.rs` (constant-time compare, the old value until `previousEndsAt`, none after a revoke). Tests: the old key is refused after its hour; a revoke ends it at once; no value is in an audit entry, an event or an error. Not built: the fetch of the key by the model address (`modelAddressKey`, Section 11), which needs the credential of the model address of task L1-11. The CLI dispatch for `anima model key` and the other model commands is integrated with L1-20 in `f2f67d603`. The correction for SF-394 is built in `cc2ef3e39`. The security finding stays Open. | tip of `compute/l1-9` |
| L1-10 | The contract of the model address, `contracts/compute/model-request.md`: the listener and its port, the Anima fields of `/v1/models`, the header `Anima-Node`, the reasons of a refusal, the report of use, the rule for the choice of a node. | RTR-001, RTR-002, RTR-005, RTR-010 to RTR-016, RTR-030, RTR-037, CMP-013 | OD-C10, OD-C7, and OD-AI1 of [ai-direction.md](../proposals/ai-direction.md) | A ruling permits the new contract (CON-001). | Written, not Done: version 0.1 of [model-request.md](../../contracts/compute/model-request.md) is on branch `compute/l1-10` (R-466 permits the writing). Its Section 12 is the part of task L1-15 (the wait, the status of a request, the queue limit, the timeout and the cancellation); its Section 13 asks for one change of K11 (the server list that the daemon writes). Still missing: a ruling that accepts the text and gives its number, and the security read SEC-C-012 after it. The RTR requirements moved to Section 4.15 of the extensions plan in the same branch (R-465) | tip of `compute/l1-10` |
| L1-11 | The model address on one computer: it lists the models from the hub, sends a request to a model server on the same computer, streams the answer, requires the model key, and reports the use to the hub. Hub API for the list, the node and the use; `anima model use`; MCP tool for the use. | RTR-001 to RTR-016, RTR-032, RTR-035 to RTR-037, CMP-013 | L1-8, L1-9, L1-10 | Tests with a scripted model server: a stream arrives with no buffer, a request with no key is refused, no prompt is in a log. A human check with `curl` on the Mac. This is also the server on the same device of BOT-049 (parked, R-196). | Built, waiting for HT-370 (merged into `dev` in `74f26eb70`, 2026-12-05, branch `compute/l1-11-model-address`; R-688). Built: `anima model address register`, `run` and `revoke`, the listener of Sections 2 and 8 of model-request.md, the hub API of Section 11 and the record of use of Section 10. Not built: `anima model address install` and `uninstall` (the user service of Section 2). Plain Chat uses the address (`c96f06c3c`). | `74f26eb70` |
| L1-11a | Make the synthetic model server of the native streaming test independent of the model-address executor, and verify its readiness before a request. Release qualification repair only. | RTR-032, SEC-C-010 | Existing model-address implementation in dev. | The fixture can accept while the gateway executor is busy; the existing authentication, streaming and private-data assertions still pass. Full native release qualification passes. | Done: the synthetic server has an independent executor and an HTTP readiness receipt. The original authentication, streaming and private-data assertions pass. Validation: 858 CLI tests, 48 concurrent streaming runs, and full native GitHub gates. | 3b986190e; [CI 47772650791](https://github.com/TheArctesian/anima.ing/actions/runs/47772650791) |
| L1-5b | The key permission `DEVICE_POLICY`: a list `permissions` on an API key, with the one value `DEVICE_POLICY`. Only a login or browser token grants it, on a write key. A key without it gets FORBIDDEN on `setDevicePolicy`; the audit entry of the creation of a key lists its permissions. `anima key create --permission device-policy`; the MCP tool `anima_compute_policy_set` is listed for a key that has it. | CAP-010, D-23 | R-335 (the design is approved; build it later). It changes K1 and K2. | Tests: a write key without the permission gets FORBIDDEN; a key with it sets a policy; only a login token grants it. | Built, not Done (branch `compute/l1-5b`, not merged). Migration 0035 adds `access.api_tokens.permissions`. K1 adds `KeyPermission`, `ApiKey.permissions`, `ApiKeyInput.permissions` and `Query.keyPermissions`. A key reads its own permissions with `keyPermissions`, so that the MCP server knows which tools to list. Only `createApiKey` sets the permissions, and only a login, browser or command-line token can call it. A read key with a permission gets VALIDATION on `permissions`. The audit entry of the creation lists the permissions. `setDevicePolicy` is not on the list of roots that are closed to each API key. A key with `DEVICE_POLICY` can select it. Any other key gets FORBIDDEN, in the backstop and in the resolver. `anima key create --permission device-policy` sets the permission. `anima key list` shows it. `anima_compute_policy_set` is listed for a login token and for a key that holds the permission. | the commit that merges `compute/l1-5b` |
| L1-12 | The spike: a connection from one device to a different device through the link, for a model request. A record in `research/compute/` with the measured delay, the direct and the relayed case, the failure cases and what the link program must change. It adds no requirement; the owner of the link ([one-click-plan.md](one-click/one-click-plan.md)) gets the requirement after the record. | SEC-C-002, CMP-003 (it proves that they can be built) | No open decision. It needs two machines on one hub. | The record exists, with a go or a no-go. With a no-go, the operator must decide the path again (R-131 names the spike as its condition). | Testing (on Nightly, `staging` at 5003f617f, 2026-12-17) (branch `compute/l1-12`, 2026-11-28): the record [peer-path-spike.md](../research/compute/peer-path-spike.md) gives a go on one machine (`pop-os`, by the operator's choice of 2026-11-28): the node is a Tailcat server of its own, the path works direct and through the relay (10 ms to the first byte through the relay), and a refused caller and a node that stops are silent. The tool is `link/cmd/peer-probe`; the gates test the path in `link/tunnel/peer_test.go`. The go of the plan waits for the run with two machines, HT-211. | — |
| L1-13 | A request to a different node: the contract of the proof that a caller sends, the list on the node of what it opens, and the path of L1-12 in the link program and the model address. | SEC-C-002, RTR-005, RTR-014, CMP-003 | L1-11, L1-12 with a go, OD-C11, and the requirement of the link in its owner | The acceptance of C1: a request from the Mac to the Linux PC and back streams; a device of a different hub is refused. A human check. | Not started | — |
| L1-14 | Image input for a model with vision, end to end, for the extraction of the engine. | CMP-007, LIBM-010, RTR-010, SEC-C-010 | L1-11 | A request with an image gets an answer; a test proves that no image is in a log. | Not started. The class list of vLLM in `daemon-core` has only text classes, so each `*ForConditionalGeneration` copy is refused; this task must make it wider (SF-377). | — |
| L1-15 | The contract of loading and readiness: the states of a copy, the wait policy and its fields, the status of a request, the pin and its return, the queue limit, the timeout and the cancellation. An addition to `model-request.md` and `model-work.md`. | FIT-020 to FIT-026, RTR-031, RTR-039 | L1-10 | A ruling permits the contract change (CON-001). | In progress (branch `compute/l1-15`, 2026-11-23, R-484): the part in K11 is version 0.8 of [model-work.md](../../contracts/compute/model-work.md), Section 11.1. The part in `model-request.md` (the wait policy, the status of a request, the queue limit, the timeout and the cancellation) waits for L1-10 | — |
| L1-16 | Loading and memory on a node: load on demand, the reservations, the unload of idle copies, the idle time as a setting, the pin and its return. Command `anima model pin` and the setting; MCP tools. | FIT-020 to FIT-026 | L1-15, L1-6 | Tests with a scripted runtime and a test clock: the first five sentences of the acceptance of C2. | In progress (branch `compute/l1-15`, 2026-11-23): builds on Section 11.1 of K11 version 0.8; it also builds the load and the unload of `model_load` and `model_unload` in the daemon, which no task built before. Built: the rules of the memory (`daemon-core` `model_work/memory/`), the router mode of `llama-server` and the loads in the daemon (`crates/daemon/src/model/load/`, tests with a fake router), the hub mutation `keepModelCopy` and `ModelCopy.load` from the last model report, `anima model pin` and `unpin` and the MCP tool `anima_model_keep`; a separate review read the daemon part and its findings are fixed. Not built: one deadline for all of a `model_load` (each wait has its own), the GPUs of a load (L1-5), the load of a found copy (MW-P15), and the stop of an idle unload that runs. The real check is HT-218 | — |
| C3-SERVE | Automatic local serving from the first request. Load and validate, plan memory across tiers, switch models, track performance and recover on failure. | FIT-020 to FIT-026, RTC-006, RTC-007, RTR-031 | C3-MAG, operator request of 2026-12-13. | Cold and warm routes, admission, fallback and streaming. | Built, waiting for HT-432. See [local serving](../research/compute/magnitude-pilot.md). | Branch `compute/magnitude-pilot` |
| C3-POOL | Adaptive single-site model inference across trusted, compute-authorized devices. Plan whole layers, measure pressure and performance and keep RPC inside authenticated transport. | RNG-001 to RNG-005, FIT-005, SEC-C-005 | C3-SERVE, operator request on 2026-12-13. | Local and split comparison, worker cleanup and loss of a peer. | Built, waiting for HT-431. See [the pair](../research/compute/model-pool.md). | Branch `compute/magnitude-pilot` |
| C3-SPEED | Calibrate model speed projections from measured local generation on the same machine. Run the available hardware checks for local and pooled serving. | FIT-005, RTR-031 | Operator request on 2026-12-14. | Isolate machines and workloads, test sparse data and outliers and record device evidence. | Built in bb6d84a60 and 80b831e61. See [device evidence and remaining checks](../research/compute/decode-checks.md). | Branch `compute/decode-calibration` |
| L1-17 | The wait policy and the status of a request at the model address. | RTR-031, RTR-039, RTR-016 | L1-15, L1-11 | Tests: wait, fail at once, too large, a timeout and a cancellation that leave no reservation; no output text that the model did not make. | Built. Verify end-to-end cancellation in HT-432. | 9bd83698f, bd9370f5e, 8456d9e6d |
| L1-18 | The Ollama form at the model address. | RTR-040 to RTR-042 | L1-11; L1-7 for `/api/pull` | A human check: an Ollama client lists and uses the models. | Not started | — |
| L1-19 | The Compute page and the compute badge. Later delivery. Direction R-380 (relayed, 2026-11-22): copy the design of LM Studio and Unsloth Studio (their real screens first, layout and behaviour, the skin of Anima), as Code copies T3 Code; within the limits of R-386 (OD-C26): the design of both from their screens, the MIT parts of LM Studio with their notices, and Unsloth Studio code ported under its AGPL-3.0-only with the limits (1) to (6) of R-386; nothing of the application of LM Studio. | CUI-003 to CUI-006 | L1-5, L1-8, L1-9 | The interface review and a human check on a real hub. | Not started | — |
| L1-20 | The Models page. Later delivery. Direction R-380 (relayed, 2026-11-22): copy the design of LM Studio and Unsloth Studio (their real screens first, layout and behaviour, the skin of Anima), as Code copies T3 Code; within the limits of R-386 (OD-C26): the design of both from their screens, the MIT parts of LM Studio with their notices, and Unsloth Studio code ported under its AGPL-3.0-only with the limits (1) to (6) of R-386; nothing of the application of LM Studio. | CUI-001, SEL-001 to SEL-003, PULL-007 | L1-7 for the first stage (the library, the fit of each variant on each machine, Pull); L1-16 for the load state and the pin of a copy on the page | The interface review and a human check on a real hub. | In progress (branch `compute/l1-20`, 2026-11-23). Built, first stage: the fit of each variant on each machine that sent its hardware values, with the memory share of its device policy (FIT-001, FIT-004, FIT-005; `Query.modelFits`, `crates/hub/src/fleet/compute/graphql/fits.rs` over the estimate of `placement/machine.rs`); the command `anima model fit` with `--device` and `--context`; the MCP tool `anima_model_fit`; Frame 9 of `docs/mockup/hosting/index.html`, drawn from the screens of LM Studio and Unsloth Studio (the mark of the publisher, the capability chips, the parameters, the variants with their quantisation and size, a fit badge for each machine, Pull); and the page Hosting > Models > Library (`apps/client/src/lib/model-library`, route `hosting/library`), with the choice of the context (4K, 8K, 32K) and the filter Fits a machine. The mark of a publisher is its brand mark from Simple Icons (UI-014; Qwen, Google, Meta, Mistral AI, Microsoft, DeepSeek, IBM, OpenAI, NVIDIA, MiniMax, Hugging Face), found by the organisation of the base model or the family of the name, in the accent colour; another publisher has its first letter. Built, second stage: on Hosting > Models (`apps/client/src/lib/model-copies`, Frame 8), the load of each copy that a model server holds (Loading into memory, In memory, In memory, answering, Unloading from memory) with its pin or its idle time, and Pin and Unpin for a copy that its machine has all the files of, over `keepModelCopy` of L1-16 (FIT-022, FIT-023); the row says "pin asked" until the next model report shows the pin. Not built: the search of Hugging Face from the page (Add from Hugging Face), the speed estimate in tokens per second, and the sort and the filters of LM Studio beyond Fits a machine. Human check: HT-217. | — |
| L1-21 | The Chat mode of the Code page (Section 8.0, R-538). Later delivery. The approved tasks of Section 8.1 follow in Section 12.5 (R-537). Direction R-380 (relayed, 2026-11-22): copy the design of LM Studio and Unsloth Studio (their real screens first, layout and behaviour, the skin of Anima), as Code copies T3 Code; within the limits of R-386 (OD-C26): the design of both from their screens, the MIT parts of LM Studio with their notices, and Unsloth Studio code ported under its AGPL-3.0-only with the limits (1) to (6) of R-386; nothing of the application of LM Studio. Local models also appear in the model picker of Anima Code (OD-C27). | CUI-002, CHAT-001 to CHAT-007 | L1-11, OD-C6 | The interface review and a human check on a real hub. | Not started | — |
| L1-22 | Models found on a node: the daemon lists the models of Ollama, Unsloth Studio and the Hugging Face cache in their fixed folders (read only), reports them in `model_report`, and the hub shows them in Hosting > Models; the operator uses one where it is, with no second download (OD-C28, use in place); the operator can add other folders at the machine. Commands and MCP tools. | PULL-012 | L1-7, the change of K11 for a file that Anima does not own | Tests with fixture folders of each tool: each model is found, a file that changed since it was found is refused at the load, nothing in the folder of a tool is written. A human check on `pop-os` with the models of the operator. | Built, not Done (branch `compute/l1-22`, 2026-11-23). Added by R-443. Built in the daemon: the walk of the fixed folders of the installation and of `modelFolders` (Ollama manifests and blobs, the Hugging Face snapshots and their links into `blobs/`, LM Studio, a folder), opened with `O_NOFOLLOW` below an open folder, with the owner rule and the limits of Section 10.2; the list `found` of `model_report`; `copy_adopt`, which reads each file, checks the SHA-256 that Ollama and Hugging Face name a blob by, and writes the record `found/<copy>.json` in the state folder; the check of each file of the record at a load (`copy_changed`, `copy_missing`); and `copy_delete`, which removes only the record. Built in the hub: the found copy (origin `found`, migration 1043), `Query.foundModels` from the last done `model_report` of each machine, `Mutation.findModels` and `Mutation.useFoundModel`, and the check of the `model` member of a result. The commands `anima model found`, `anima model find` and `anima model use`, the MCP tools `anima_model_found`, `anima_model_find` and `anima_model_use`, and Found on the machines in Hosting > Models (Frame 8 of `docs/mockup/hosting/index.html`). Not built: the check at a load is not called by a server start yet, because the start of a server with a copy is task L1-8; the claim loop in the running daemon (the wiring task of L1-6). The first probe on `pop-os` (2026-11-23, the library of the daemon on the real folders, with no claim loop) found only `gemma4:26b` of Ollama and none of the 13 models of the Hugging Face cache, for two causes, both corrected on this branch: the umask 002 of Pop!_OS makes each folder of the home writable by its group, which the owner rule refused (R-482: the private group of the user of the daemon may write); and the downloader of Unsloth Studio keeps each large file once in the shared store `blobs/<xx>/` of the cache, behind a second link that the walk did not follow (it now follows that one link shape, R-443). A `mmproj*.gguf` file is now the projector of the models of its folder, not a model. After the corrections the probe found 10 models (2 GGUF); `copy_adopt` of `gemma4:26b` read 18 GB in 103 s, its SHA-256 held, the check at a load read it again in 80 s, and no file of the folders changed. Human check: HT-212. The change of K11 is version 0.6 of `contracts/compute/model-work.md` (R-444): the type `copy_adopt`, the found copy used where it is (Section 2.3), the check of its size and SHA-256 at each load (`copy_changed`, `copy_missing`), the folders read and never written (Section 10.2), the settings `findModels` and `modelFolders`, and the list `found` of `model_report`. A found model of safetensors waits (MW-P10). | — |
| L1-NEW-browse | Browse and search of Hugging Face on Hosting > Models (R-746): the search of the approved organisations (LIBM-004; `unsloth` first), sort, the short featured list of Anima, and the community search of all owners as a hub setting that is off by default. The hub makes the read; the `anima` command and the MCP tool; the page adds a repository to the library through `addLibraryModel` and pulls through the pull of L1-7, with the fit badges of `modelFits`. Beside L1-20, not part of it. | LIBM-003, LIBM-004, PULL-001, FIT-001, MCP-008, LOG-007 | L1-4, L1-7 | Tests against recorded answers of a search; the interface review; a human check on a real hub. | In progress (branch `compute/models-hub-browse`, 2026-12-05). The K1 text is drafted and reviewed (Section 4.1.1). | — |
| L1-NEW-open | Open model sources (R-751, Section 4.1.2): any Hugging Face repository can be added after a confirm of a person that the organisation is not trusted; the approved list becomes the trusted list; the community search is on by default; the machine's `organisations` has no default list. Hub, command `anima model add --untrusted`, client confirm step on Hosting > Models > Hugging Face; daemon. | LIBM-003, LIBM-004, SEC-C-009, PULL-005 | L1-NEW-browse | Tests of the hub read, the daemon check and the client store; a separate security review; a human check on a real hub (HT-313). | In progress (branch `compute/models-open-sources`, 2026-12-05) | — |

### 12.5 Tasks of the full chat page (approved, R-537)

These tasks serve Section 8.1. R-537 approves them (CH0). R-197 (OD-C13) decides two stages with tasks CH0 to CH12; the four "no" answers of R-197 add CH13 to CH19, and R-205 (tools in stage 1) adds CH20 for the grants of each member. They also wait for task L1-21 (the Chat page of CHAT-001 to CHAT-007). By R-538 (Section 8.0) each task changes the shared parts of the Code page where these exist: CH1 the list of conversations, CH2 its search, CH3 the composer and the thread view, CH4 the safe render and the notices of the thread view, CH5 the attachments of the composer, CH6 the saved items of the composer, CH12 the mockup of the Code page. One pull request for each task. The size of each task is a few hours to three days (an estimate).

| Task | Stage | Content | Requirements | Needs | Check | State | Commits |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CH0 | — | The operator approves CHAT-008 to CHAT-045 with a ruling, as Chat mode of the Code page (OD-C31; OD-C12 to OD-C21 are decided, R-197 and R-205; R-538) | — | The operator | — | Done (R-537, operator, 2026-11-28) | — |
| CH1 | 1 | The local store of the client: the conversations, the list, rename, pin, archive, delete, folders; the format of the JSON export (a contract in `contracts/chat-export.md`) | CHAT-008, CHAT-009, CHAT-011, CHAT-012, CHAT-025 (stage 1), CHAT-033 | CH0; L1-21 | Unit tests of the store and the export; a delete removes each part | Not started | — |
| CH2 | 1 | The search on the client | CHAT-010 | CH1 | Unit tests; no text leaves the client | Not started | — |
| CH3 | 1 | Edit and regenerate with versions of a message; the context check | CHAT-014, CHAT-015 | CH1 | Unit tests of the versions and the token estimate | Not started | — |
| CH4 | 1 | The safe render of an answer, and the failure states | CHAT-028, CHAT-031, CHAT-032, CHAT-034 | CH1 | Tests: HTML, script, a remote image and a link in an answer do nothing; each refusal of RTR-016 shows as an error | Not started | — |
| CH5 | 1 | Attached files and images; the file reader in a worker with no network | CHAT-016 to CHAT-018, CHAT-029 | CH1 | Tests: limits, a file that cannot be read, no network from the reader | Not started | — |
| CH6 | 1 | Saved prompts with variables, and presets | CHAT-021, CHAT-022 | CH1 | Unit tests | Not started | — |
| CH7 | 1 | The privacy text and the trust boundary, the logs check | CHAT-026, CHAT-027, CHAT-030 | CH4, CH5 | A test that the client sends to the model address only; a log test (LOG-007) | Not started | — |
| CH8 | 2 | `/v1/embeddings` at the model address for a validated embedding model (an addition to RTR-010 and its contract) | CHAT-020 | CH0; OD-C15; L1-11 | Tests at the model address | Not started | — |
| CH9 | 2 | Knowledge sets and retrieval on the client | CHAT-019, CHAT-020 | CH8, CH5 | Tests: whole text when it fits, retrieval when not, the names of the documents in the answer | Not started | — |
| CH10 | 2 | The sealed store on the hub: the hub API, then `anima chat` commands, then the read-only MCP tool of titles, then the sync of the client | CHAT-025 (stage 2), CHAT-033, CHAT-035, CHAT-036 | The vault (extensions plan Section 2.4); OD-C12 | Hub tests: the hub keeps no plain text; the command coverage test (CMD-031); the MCP tool gives only the titles and dates of the caller, never a different member, and each call is an audit event | Not started | — |
| CH11 | 2 | Members and shares | CHAT-023, CHAT-024 | CH10; MBR-001 to MBR-005; OD-C16, OD-C17 | Hub tests: an admin cannot read a member's conversation; a share is read only and ends | Not started | — |
| CH12 | — | The interface review against the mockup, the security review of the boundaries (CHAT-030), and the entry in [need-human-testing.md](../need-human-testing.md) | All | CH1 to CH7, CH13 and CH15 to CH19 (stage 1); CH8 to CH11 and CH20 (stage 2); CH14 | The review records; a human check on a real hub | Not started | — |
| CH13 | 1 | Two models side by side, with the memory check before a second local load | CHAT-038 | CH3, CH4 | Tests: a node that cannot hold both refuses and suggests a different choice; no model that is in use is unloaded | Not started | — |
| CH14 | — | Cloud models of the model gateway in the Chat page: the "Cloud" group, the labels, the notice, local as the default | CHAT-013, CHAT-027, CHAT-030, CHAT-039 | CH4; the model gateway (MGW-001 to MGW-007, MGW-012) is built | Tests: nothing is sent before the notice is confirmed; no provider key in the client; embeddings never go to the gateway | Not started | — |
| CH15 | 1 | The security review of tools in the chat: the threat model, the sandbox, the grant store, the click rule against R-196; it answers the [NEEDS CLARIFICATION] markers of CHAT-040 to CHAT-044 | CHAT-040 to CHAT-045 | CH0 | A review record that the operator accepts | Not started | — |
| CH16 | 1 | The grants of the operator and the audit of tools: hub API, `anima chat tool` commands, the grant screen, the click for a tool that acts on a machine, the display of each call | CHAT-040 (stage 1 part), CHAT-041, CHAT-045 | CH15; CH4 | Tests: each tool is off by default; a grant does not skip the click; an audit event has no text of the arguments | Not started | — |
| CH17 | 1 | Web search | CHAT-043 | CH16; the Secrets extension (EXT-010) when the provider needs a key | Tests: only the search words leave; no page loads by itself | Not started | — |
| CH18 | 1 | Code execution in the sandbox | CHAT-042 | CH16 | Tests: no network, no machine, no file of the client unless granted; the limits stop a run | Not started | — |
| CH19 | 1 | MCP and OpenAPI tools that the operator adds | CHAT-044 | CH16; the Secrets extension (EXT-010) for a server key | Tests: the key stays on the hub; the output of a tool is rendered as untrusted text | Not started | — |
| CH20 | 2 | The grants of each member: a member grants their own tools; an owner or an admin can only make a tool unavailable for the hub | CHAT-040 (stage 2 part) | CH16; CH11 | Tests: a member cannot use the grant of a different member; an admin cannot grant a tool for a member | Not started | — |
| CH21 | 1 | Keep Chat available on desktop. Discover models for the selected hub and show registration failures. Render safe OpenUI replies by default (operator, 2026-12-16). | CHAT-013, CHAT-028 | CH0 | Test discovery, registration, rich replies and safe fallback | Built, awaits HT-444 | Client and browser tests |
| CH22 | 1 | On first desktop Chat use, register this enrolled computer automatically. Never replace or restore access automatically (operator, 2026-12-16). | CHAT-013, RTR-004 | CH0 | Check first use, concurrent opens, revocation and hub identity | Built, awaits HT-445 | Hub and desktop tests |
| CH23 | 1 | Extend local Chat and Code with runtime discovery, load feedback, Codex, delegated tools, in-thread selection and remote controls, context and memory estimates, remote discovery and resume, runner handoff, automation, custom endpoints and model management. | CHAT-013, R-385 | CH0 | Test selection, route isolation and a real tool call | Built, awaits HT-446 | [HT-446](../need-human-testing.md) |
| CH24 | 1 | Complete local Chat and Code (operator, 2026-12-17). Searchable conversations, long histories, summaries, attachments, prompts and sampling, shared picker and model switch consent. Runner handoff, context and task-based model selection. LM Studio, endpoint settings, credentials, remote models, fit, benchmark, deletion, disk and performance controls. | CHAT-008 to CHAT-018, CHAT-022, CHAT-027, R-385 | CH23 | Exercise each direct route and review privacy boundaries | Built `0eb8737f4`, awaits HT-446 | [HT-446](../need-human-testing.md) |
| CH25 | 1 | Claude in Chat through the person's own Claude Code sign-in (operator, 2026-12-23, R-932): the "Cloud" group, the labels, the notice, no tools, local as the default. | CHAT-013, CHAT-027, CHAT-039 | CH0 | Tests: nothing is sent before the notice is confirmed; a start with a tool or an API key is refused; a local fault does not stop a cloud chat | Built, awaits HT-521 | Client, browser and desktop tests |
| CH26 | 1 | ChatGPT in Chat through the person's own Codex sign-in (operator, 2026-12-23, R-934): the group, the labels, the notice and the rule of no tools of CH25, for the provider OpenAI. | CHAT-013, CHAT-027, CHAT-039 | CH25 | Tests: nothing is sent before the notice is confirmed; Codex starts with no tool and no MCP server; a sign-in with an API key is refused; a change from Anthropic to OpenAI shows the notice again | Built, awaits HT-523 | Client, browser and desktop tests |
| CH24-HOME | 1 | Correct Home in Chat history. In WebKit it leaves the history in place and can move focus to a draft. | R-538, MOT-002 | CH0 | With focus on Messages, press Home during and after the return to the latest reply. Check that the first line appears, focus stays on Messages and the draft stays unchanged. Check editor and modified keys separately. | Not started | — |

Prompt for each task: "Follow AGENTS.md 'Start of a session'. Claim and build task CHn of docs/plans/compute-plan.md Section 12.5. Read Section 8 and 8.1 first. Build only what the row says, in the order of CMD-030. Run the check of the row, then bun run quality:documents and bun run gates."

### 12.6 Automatic model serving

**Approved work, 2026-12-15 (R-888).** This section extends the four C3 tasks in Section 12.4.
It serves work plan row 4.5. R-878, R-879 and R-880 retain their scope. R-888 approves the next steps. The last row for more than two machines belongs to row 4.12
and stays parked. See the decisions in Section 15. Automatic selection stays
on by default wherever model work is allowed.

**User outcome.** On a clean supported machine, select a model, see the expected
speed and select **Download and run**. After download, use the same model ID in
chat and at the model address. Anima prepares the runtime, checks the load and
shows the first answer. Later requests reuse a healthy worker. The user can
cancel the wait, inspect the choice or restrict it to one machine.

**Existing evidence.** Start with the [engine measurements](../research/compute/magnitude-pilot.md),
[placement trials](../research/compute/model-pool.md) and
[device checks](../research/compute/decode-checks.md). The two-device trial under a
memory limit saved 37.51 seconds over six warm requests. Including startup and
warmup it cost 89.01 seconds more than local service. A test that measures only
warm decode can select the slower first session. Before this work the daemon tried a
pool before Magnitude. The previous speed correction grouped local runs by machine,
repository and size without distinguishing the engines.

#### 12.6.1 What to build first

1. Agree on the candidate, measurement and failure records. Capture the present
   choices and timings before changing them. Use the same fixtures in each phase.
2. In parallel, prepare a clean machine, collect device measurements and repeat
   the two-device test with stock software. Start with the existing C3 builds.
   Repeat the checks through the new installer before release.
3. Use the records to project speed and rank all feasible choices. First log
   which choice the new rule would make. Keep the existing choice active during
   this comparison. Do not start extra workers for a comparison on a busy node.
4. Qualify local selection, then the pair, then automatic changes between
   requests. Deliver the explanation and controls with each change. A failure
   of the pair must not delay a qualified local release.
5. Add hardware one combination at a time. Keep a tested local path for each.
   Review larger pools separately after the pair is in daily use.

#### 12.6.2 Installation and admission

- Use the existing daemon installer. Propose a default list of approved runtime
  sources in the signed release (OD-C33). An explicit local list, including
  an empty list, takes precedence. A broken file stops installation. Keep
  the Hub unable to supply executable URLs or change the list.
- Check the OS, processor, driver, accelerator, free disk, download size,
  archive digest, version, advisories and launcher permissions before use.
  Replace placeholder version floors and advisory lists. Check installed
  executable hashes on reuse, including the launcher allowlist. File presence
  alone cannot establish integrity. Verify the runtime can enumerate the expected device and pass a small load.
  Include the required CUDA libraries and the verified Metal worker where
  distribution permits. Record the source, licence and update procedure for each
  artifact. Refuse an unsupported combination and explain the missing dependency.
- Install into a private temporary directory. Publish atomically after validation.
  Share one install across requests. Keep the last working permitted release for
  rollback. Test offline reuse, a full disk, a corrupt archive, an interrupted
  download, a revoked build and cancellation by one of two waiting clients.
- Keep the chosen model, variant, explicit node, context, pin, reservation, wait
  limit and device policy. Apply the existing checks for untrusted model sources.
  A request cannot enable model work, grant peer access or switch to a cloud model.
- Before ranking, reject unsupported formats, architectures, quantizations,
  modalities and context sizes. Use GGUF metadata when available. Check
  Magnitude support before starting its worker. Include a fixture for the
  unsupported DeepSeek architecture in the tested release. Until a path can
  accept other contexts, constrain its preview to the supported 4096 tokens.
  Check that a cached CPU build cannot hide an eligible GPU build. Allow
  bounded retries of a different permitted version of the same backend.
- Finish L1-5 enforcement in the daemon. Recheck the effective Hub policy
  and local switch on install, reservation, load, return from idle and peer
  recovery. Use the existing drain deadline. Prevent automatic restart after
  revocation. Cover expired policy and a loss of contact with the Hub.
- Budget each device separately. Count resident weights, whole layers, output
  tensors, runtime workspace, KV growth to the admitted context for each slot,
  transfers, existing reservations and safety headroom. Count unified memory
  once. Check disk space and available I/O for paging. Do not move live KV.
  Reserve again against current capacity before launch. Release all partial
  reservations on failure. Do not weaken these checks to achieve a speed target.

#### 12.6.3 Measurements and estimates

Keep the [model work contract](../../contracts/compute/model-work.md) responsible
for device facts and reservations. Use the [model request contract](../../contracts/compute/model-request.md)
for wait, usage and failure. Specify optional fields, migration, retention,
authorization and mixed-version tests before changing either interface.

- Measure available RAM, GPU or unified memory bandwidth and effective disk
  reads with bounded, disposable data. Probe a permitted peer over the same
  encrypted path used for inference. Measure latency and sustained throughput
  in both directions. Respect idle, power, thermal and disk policy. Stop on
  contention. Never clear the system cache or change global memory settings.
- Use fixed synthetic prompts to measure load, validation, time to first token,
  prompt processing, decode, total time, memory peaks and physical disk reads.
  Separate cold starts from warm reuse. Use passive timing for normal requests.
  Never benchmark by replaying a user's request. Keep prompts, answers and
  token IDs out of measurement records.
- Capture the engine, version, device set and layer placement at dispatch.
  Record the timing source, prompt cache reuse and stream backpressure.
  Bind the completion to that placement even if the peer has since left.
  Group measurements by model revision and variant, hardware and driver,
  context, input and output length bands, concurrency and memory pressure.
  Use a separate record for failures. Exclude partial streams, retries, timed-out
  runs and unknown placements from successful decode samples.
- Start with the existing 14-day history and bounded reads. Prefer recent
  matching samples. Fall back to comparable workloads, then to a hardware
  estimate. Invalidate stale evidence on a runtime, device, policy or link
  change. Test an older Hub and daemon, duplicate receipts and changes of owner.
- Give each text variant a pre-download range in tokens/s for each eligible
  machine and placement. Use manifest sizes, architecture and active expert
  counts where known. Mark assumptions about missing metadata. If only size
  is known, label a reference estimate. If size is unknown, try metadata lookup,
  then show what is missing. Never present an unknown as zero or a speed as
  proof of fit. Use suitable units for non-generative models.
- Track observed median, sample count, age and source of the range separately.
  Evaluate predictions on later requests excluded from calibration. Record
  midpoint error and interval coverage by engine and memory tier. Compare
  with the present estimate on the same requests.

#### 12.6.4 Choose a placement and keep it healthy

1. Build one list for the selected copy. Include local llama.cpp with resident
   or paged weights, eligible local Magnitude and permitted whole-layer splits.
   Allow local paging without a configured peer. Add feasible layer counts. Retain a reason for each rejection.
   Use one admission rule for preview and load. Keep the current routing rule
   for choosing a node when the caller names none (OD-C10). Enumerate without
   evicting a working server. Check actual placement against the plan after
   load. If validation fails, restore the last feasible permitted placement.
2. Prefer a healthy resident local copy. Under pressure compare all eligible
   options, including Magnitude when a peer is available. Estimate milliseconds
   per output token for each offload choice (FIT-011). For an interactive request,
   estimate time to first token and completion separately. Add queue time,
   remaining startup, transfer and validation once, then prompt processing and
   decode. Include per-token network cost only when the end-to-end measurement
   does not already include it. Start with one request. Amortize startup only
   across known compatible queued work. Show download time separately.
   Use a fixed short and long scenario for a preview. For a request, use
   token counts and bounded output estimates available locally. Keep user
   content out of the Hub and the synthetic trials.
3. Use observed data when comparable. For a new combination, estimate first
   and benchmark only the best plausible alternatives within the time and
   resource budget. Reuse results. Give a waiting user priority over further
   trials. A first chat must not wait for an exhaustive search. Reuse an
   existing placement and test at most one alternative per idle period. Stop
   when the device becomes busy. Cache the decision by model, hardware,
   software, link and pressure state. Reuse a failed compatibility check
   until its inputs change. Retry transient failures after the cooldown.
   If evidence is sparse or tied, prefer local. A feasible split can
   serve an otherwise infeasible request after validation. Treat an absent
   or failed local timing as unknown. Only the admission check can declare
   local service infeasible.
4. Initially require more than 10% measured improvement in total service time
   to leave a feasible local placement under pressure. Include the switch cost.
   Respect the caller's deadline and avoid a first-token regression beyond
   the acceptance target below. Keep the present ten-minute cooldown after a
   loss. Test these values before changing them. Record the winning reason.
5. Reassess on a queued request, sustained pressure, a changed link or device
   policy, a lost lease, or a worker failure. Debounce changes. Share pending
   work and serialize competing transfers. Drain a healthy session before
   replacing it. On loss or revocation close the affected path, reclaim
   resources and report any interrupted stream. Never replay a dispatched
   request. Recheck local admission for the next request. Explain when no
   option fits. Verify restart cleanup for orphaned workers and leases.

#### 12.6.5 What the user sees

Expose the placement decision through the Hub API, CLI, MCP and client in that
order (CMD-030). Reuse Hosting → Models, copy details and chat. Check the
existing mockups when changing layout.

- Before a pull, show the recommended machine, fit at the selected context,
  expected decode range and first-use delay. Show other usable choices and
  reasons for exclusions on expansion. A device with no report gets a labelled
  reference, never a false promise that the model will load.
- During preparation, show download, runtime setup, queue, load, validation
  and readiness. Explain a long first start. Honor the client wait limit.
  Complete L1-17 using Section 12 of the model request contract. Keep request
  status at the model address. Report preparation details outside the token
  stream. Test waits of 0, 120 and 900 seconds, the 33rd waiter, duplicate
  identifiers and expiry. Test disconnect and explicit cancellation. Stop a
  pending unpinned load when its last waiter leaves. Keep other callers running.
  Never expose credentials or a trust grant through MCP.
- During use, show measured speed alongside the estimate, engine and version,
  participating devices, layers, memory by tier, bottleneck and reason for a
  fallback. Mark pooled service experimental. Offer local-only operation,
  a bounded recheck and actionable recovery for missing drivers or permissions.
  Suppress unauthorized device details. Show estimate sources without hover.
  Test keyboard use and narrow layouts.

#### 12.6.6 Tasks and dependencies

C5-MULTI stays parked until the decision in OD-C34. Existing hardware checks
can continue under the approvals in Section 12.4. Each code change includes its
tests, backward compatibility and a path back to the last qualified behaviour.

| Task | Content | Requirements | Needs | Check | State | Commits |
| --- | --- | --- | --- | --- | --- | --- |
| C3-BASE | Record the baseline and define the candidate, budget, reason and timing fields in the contracts. | CAP-006, FIT-005, RTR-037 | C3-SERVE, C3-POOL, C3-SPEED | Replay recorded inputs with deterministic decisions. Check old and new peers. | Built. See the dispatch and policy contracts and the pre-change evidence above. | af0644f2a, 18ef5d613 |
| C3-INSTALL | Supply approved defaults and verify a clean first run and rollback. | CAG-008, RTC-006, RTC-007 | C3-BASE, OD-C33 | Clean Linux CUDA, CPU and Apple Silicon installations without editing files. Cover bad packages and offline reuse. | Built. CUDA and Metal installs exercised. Clean CPU, signed release and rollback qualification remain. | 6265c0651, f073b92e7, 48704890e, 821d7d772 |
| C3-SAMPLE | Measure hardware, links and engine performance. Bind usage to the placement at dispatch. | CAP-006, FIT-003, RTR-037 | C3-BASE | Check limits, expiry, contention, privacy and a split that ends before reporting. | Partial. Dispatch, local bandwidth and bounded measurements built. Accelerator bandwidth and contention checks remain. | 337901587, a894754a4, af0be2718, 078efb318 |
| C3-PAIR | Qualify the stock CUDA coordinator and Metal worker with a real request. | RNG-001 to RNG-005, SEC-C-005 | C3-BASE, repeat after C3-INSTALL | Record the physical tests in Section 12.6.7 including refusal and recovery. | Partial. Isolated Mac smoke test and paired harness. Stock Keychain enrolment and physical fault matrix remain. | f77ad097d, d55b8a513, 821d7d772 |
| C3-POLICY | Complete local policy propagation and enforcement for L1-5. | CMP-002, CAP-010 to CAP-013 | C3-BASE, OD-C35 | Revoke during setup, serving and idle return. Check the drain in HT-161. | Built. Signed grants and local-only control. Physical drain check remains in HT-161. | acb60bf51, c93388b20, 8456d9e6d |
| C3-CANDIDATES | Enumerate valid local and split placements without side effects. | FIT-001 to FIT-005, FIT-024 | C3-BASE | Test context growth, one unavailable peer, same-backend retries and changing budgets. | Built for eligible local and single-peer GGUF loads. Additional platforms require qualification. | e6182b1c5, 92ee6b67b, 078efb318 |
| C3-PREDICT | Project cold and warm performance by variant, engine and placement. | FIT-001 to FIT-005, CAP-006 | C3-SAMPLE | Compare unseen runs with the existing estimates. Include missing data. | Partial. Reference and machine ranges, runtime cohorts and cold and warm observations. Per-tier held-out comparisons and split predictions remain. | c70f601c0, 55ecae138, d55b8a513 |
| C3-CHOOSE | Compare all eligible candidates before loading one. | FIT-010 to FIT-012, FIT-024, RNG-002 | C3-PREDICT, C3-CANDIDATES, C3-MAG | Force each candidate to win and to fail. Include a split that loses to Magnitude and one that loses on startup. | Built. Compare one challenger at a time. Verify cold and warm wins by tier before expanding defaults. | 6d808a15f, 078efb318, 40e8f3f0a |
| C3-ADAPT | Replan between requests and recover on loss or policy change. | FIT-020 to FIT-026, SEC-C-005 | C3-CHOOSE, C3-POLICY, C3-PAIR for live peer tests | Pressure, revocation, disconnect, restart and simultaneous callers. No replay, leak or repeated switching. | Built. Pressure, revocation and cooldown checks. Physical recovery testing remains. | c589c2195, e6a37427e, 40e8f3f0a |
| C3-EXPLAIN | Deliver progress, projections, reasons and controls with each phase. | FIT-005, FIT-026, RNG-004, CMD-030 | C3-BASE, L1-17 for progress, each corresponding API | Verify agreement across interfaces, accessibility and unprivileged views. | Partial. Wait progress, projection basis, layer counts and local-only controls built. Verify accessibility and previews in HT-432. | 5b0121887, 0bf46d138, 90d6a3774 |
| C3-RELEASE | Qualify local and paired service separately. Publish supported combinations and recovery instructions. | RTC-007, RTR-031 | C3-INSTALL, C3-POLICY, C3-CHOOSE, C3-EXPLAIN and L1-17. Add C3-PAIR and C3-ADAPT for the pair. | Apply Section 12.6.7 and record the build and results. | Qualification in progress. No new combination certified. Signing and release matrix remain. | f77ad097d, d55b8a513, 821d7d772 |
| C3-RUNNERS | Pilot RustingStrata on the same GGUF first. Evaluate NInfer and ExLlamaV3 only with matching artifacts. Keep unqualified engines outside automatic routing. | FIT-005, FIT-024, RTC-007, SEC-C-005 | C3-BASE, C3-CHOOSE | Test generation, draft mode, cold and warm timings, memory, cancellation, artifact identity and quality. | Pilot built. See [measurements](../research/compute/runner-pilot.md) and HT-441. Quality review remains open. | 2b2da8db0, 4d49c6c07, fc621ecee |
| C3-AUTO | Validate the local pilots. Automatically select a qualified runner per model and machine. | FIT-005, FIT-010 to FIT-012, FIT-024, RTC-007 | C3-RUNNERS, C3-CHOOSE | Check measured wins, invalidation, actual generation, quality, memory and safe fallback. | Built. [Local device trials](../research/compute/runner-pilot.md#automatic-selection) for managed CUDA Qwen GGUF. HT-441 remains open for operator review and installed chat. | 59507509b, 4de21f24d, efb2b3da9 |
| C3-HARDWARE | Extend local backends and two-device combinations in stages. | FIT-005, FIT-024, RTC-007 | C3-RELEASE for the relevant path | Run the same matrix on each supported combination before enabling it. | Partial. Native backend preflight and per-GPU budgets built. Vulkan requires explicit configuration pending hardware qualification. | 92ee6b67b, 821d7d772 |
| C3-MTP | Use the draft head (multi-token prediction) that a GGUF model keeps in its own file, on a local llama-server load. | FIT-005, FIT-024, RTC-007 | Operator request on 2026-12-24, C3-HARDWARE for each other backend | Check that only a known architecture with a head is told to draft, that a crash loads once more with no draft, and the speed on the real runtime. | Built for Metal and text models. The size of the gain in speed is not established: see the [checks](../research/compute/draft-head.md). CUDA, Vulkan, CPU, split loads and copies with a projector load with no draft until they are measured. | Branch `compute/llama-mtp` |
| C5-MULTI | Evaluate more than one remote worker at one site. | RNG-001 to RNG-005, PH-C-001 | OD-C34, C4 go, C3-PAIR | Compare with the best single peer. Lose one worker at a time. | Not started | — |

#### 12.6.7 Acceptance and rollout

Use the same revision, quantization, context, sampling settings, output budget,
driver and device limits for each comparison. Record actual allocations. Compare
with the best feasible existing path. Randomize or alternate order. Use the same
paging mode and process limits including file cache with swap disabled for the
constrained pair. Verify late physical reads before claiming SSD spill. Remove
temporary weights and credentials. Leave installed models and global settings alone.

| Test | Evidence to retain |
| --- | --- |
| Fresh install and ordinary chat | No source file edits. A real pull, validation, streamed answer, second warm request, cancellation, idle unload and offline reuse. Run [HT-430](../need-human-testing.md#ht-430--local-magnitude-worker-c3-mag) and [HT-432](../need-human-testing.md#ht-432--first-request-model-switch-and-recovery-c3-serve), including negative cases. |
| Matched performance | A small dense GGUF, a resident sparse model, a sparse model forced to page and an unsupported combination. Short and long inputs, short and long generations, one and two clients. Record cold setup, first token, total, tokens/s, peak RAM and VRAM, disk and link bytes and failures. |
| Independent machines | Run [HT-431](../need-human-testing.md#ht-431--adaptive-two-device-inference-c3-pool) with a stock Linux CUDA machine and an Apple Silicon Mac using its normal Keychain. Check automatic discovery without pins, a real split with nonzero remote layers, a local win and a local refusal. Record both daemons' reservations and traffic. A single GPU shared by two processes is only a protocol test. |
| Safety and lifecycle | Test unrelated identities, changed digest, denied permissions, low battery, pressure warning, abrupt peer loss, a long stream, a second client, expired lease and shutdown. Check process and listener cleanup, memory release and one terminal result per request. Never override OS pressure to force a successful split. |
| Correctness and regressions | Check model identity, tokenization, stop conditions, context bounds and a small deterministic answer set. Compare equivalent output across backends within documented tolerances. Include malformed metadata and an old client. Reject a fast invalid result. |

**Proposed targets for review.** Use a small deterministic suite on each change.
Reserve real hardware for changes that affect execution and for release checks.
Screen alternatives with three paired repetitions. For each proposed default,
collect at least 20 paired warm requests across distinct prompts and three
independent cold starts per finalist. Report medians, warm p95 and all cold
times. Repeat noisy comparisons. Keep the previous choice if results conflict.
Use these initial criteria to decide whether to expand deployment.

- No unauthorized placement, replay, corrupted result, breached reservation
  or leaked listener. A failure here blocks the affected path.
- For each supported tier, compare at least 20 held-out requests. Target
  median absolute percentage error at most 25% for calibrated decode and
  at least 80% range coverage. Publish interval width. Compare against the
  current heuristic to prevent gains from simply widening ranges.
- Under pressure, require a measured win as in Section 12.6.4 or a successful
  load where local service is infeasible. For feasible local service, target
  warm p95 time to first token within 10% of the local baseline or better.
  Verify the first session separately. If no option improves it, keep local.

Release the comparison in observation mode first, then automatic local choice,
then the qualified experimental pair. Keep the existing default automatic
behaviour during rollout. Allow the release policy to withdraw one engine or
device combination without a data migration. Drain existing work when safe.
On rollback retain the last allowed local engine, the original model and user
settings. Record the commit, exact hardware, commands, results, failures and
untested cases in the existing research records before closing any task.

For C3-HARDWARE, test two GPUs on one host first. Then qualify an additional
local backend such as Vulkan or ROCm, followed by another same-site pairing.
Require capability checks and installation, correctness, pressure and recovery
results for each combination. For C5-MULTI, bound the candidate search, require
all reservations before loading, budget each hop and compare against the best
one-worker result. Keep cross-runtime rings and cross-site service outside this work.

#### 12.6.8 Parallel delivery

Use a lead and up to three subagents. These are work assignments, not extra
tasks. Each active task has one owner, claim, branch and worktree. The lead
updates the plan and integrates the contracts, shared types, migration numbers,
generated bindings and interface coverage. Other owners propose changes to
shared files through the lead. Each owns its tests. Reuse the same interfaces
and fixtures in every worktree. Never share a Cargo target directory.

| Wave | Lead | Agent A | Agent B | Agent C | Handoff |
| --- | --- | --- | --- | --- | --- |
| 0. Baseline | C3-BASE, define the versioned records and rejection reasons | Inventory permitted releases, dependencies and digests | Capture existing choices and estimate errors | Reserve devices and prepare reproducible scenarios | Land the contracts and examples for a resident model, spill, split and refusal before dependent code. |
| 1. Foundations | Complete L1-17 status, cancellation and wait tests | C3-INSTALL, including offline recovery | C3-SAMPLE, telemetry and receipt tests | C3-PAIR, stock pairing and fault tests on the existing build | Initial install results, traceable receipts and a repeatable pair test. A blocked Mac does not stop local work. |
| 2. Decision | C3-EXPLAIN, expose the read-only preview in interface order | C3-CANDIDATES, pure enumeration and budget tests | C3-PREDICT, independent estimates and held-out tests | C3-POLICY, policy propagation and draining | Run all three components against the same examples. Resolve fit disagreements before enabling selection. |
| 3. Integration | Wire selection results and fallback reasons into each interface | C3-CHOOSE, comparison and launch | C3-ADAPT, state transitions and fault tests against a fake clock | Repeat C3-PAIR through the real installer and prepare release evidence | Land selection first. Then connect the lifecycle owner to the real controller. |
| 4. Qualification | C3-RELEASE and rollback rehearsal | Fix install or candidate failures | Check predictions and selection against withheld runs | Execute the hardware matrix once and publish the raw timings without user data | Decide separately for local service and the pair. After release, place each additional backend in its own worktree. |

**Work boundaries.** Agent A owns daemon installation, release selection and the pure
layer planner. B owns measurement, Hub placement estimates and later an isolated
lifecycle module. C owns device tests and local permission checks. The lead owns
request routes and status. B owns the receipt writer while the lead owns the
request handler. Keep the common dispatch record in C3-BASE. Only A edits
`load/offload.rs` and `load/pool/controller.rs` during selection. Hand those files
to B after the comparison tests pass. The lead owns the client integration in
`model-library` and `model-copies`, the Hosting mockups and the corresponding
coverage records. Reuse C3-EXPLAIN for each interface increment.

**First handoff.** Agree on a pure function that maps a copy, requested
context, allowed devices, resource snapshot and observations to ranked
placements and reasons. Keep the load operation separate. Provide versioned
examples for each outcome and a replay command with no GPU or network
dependency. Include a stale snapshot and a failed baseline. Check that all
owners get the same verdict before linking their components.

**Scheduling.** Start downstream tests on the agreed fixtures as soon as the
contracts land. Do not wait for a whole wave to finish. The critical path for local
selection is C3-BASE, the slower of candidate enumeration and calibrated estimates,
C3-CHOOSE, then local qualification. Installation, device policy, cancellation
and explanations must also pass before that release. Keep the pair trials and
larger hardware work off this path. When a peer is unavailable, start C3-POLICY and local
fault tests. Retain the open physical check. If the default catalog decision
is pending, use an explicit test source for installer and planner fixtures.

**Cost control.** Stop a candidate early after a compatibility failure or
a missed safety check. Run the expensive matrix only on viable finalists.
Use the prior release measurements to select representative regression cases.
Do not require downloading a large model to test a metadata or UI change.

Run targeted tests in parallel. Serialize full gates on one host and time only
one benchmark at a time on each shared GPU, disk or link. Use one verified
read-only weight cache and private test state per run. Do not run a large build
on a machine during timing. At each handoff, report the commit, contract version,
test command, evidence and unresolved failures. Integrate small changes in
dependency order through the merge train. Recheck the combined path before
enabling it. Assign a different owner to review the admission and failure tests.

## 13. Repository changes

Version 0.2 named `crates/compute-daemon/`, `crates/compute-daemon-core/`, a `router/` folder in the hub, `contracts/compute/daemon-protocol.md` and `router-api.md`, and `deploy/headscale/` with `tag:compute` and a DNS record. None of them exists on `main`. The daemon is `crates/daemon` and `crates/daemon-core`; the tool inventory is `crates/daemon-core/src/inventory/` and `crates/hub/src/fleet/metrics/capabilities.rs`.

```text
crates/
├── hub/src/fleet/compute/
│   ├── capabilities/   Hardware values, verdicts, device policy
│   ├── library/        Models, variants, aliases, approved sources, capability tags
│   ├── placement/      Runtime choice, fit estimate, offload ranking, ring planner (pure)
│   ├── copies/         Copies and their states, validated combinations, pulls, model work
│   ├── use/            The record of use (R-465: the model gateway owns it)
│   └── rings/          Level 2: rings and conformance results
├── daemon/             anima-daemon: the model work at the I/O edge (runtimes, pulls)
├── daemon-core/        The logic of the model work with no I/O (CAG-007)
└── anima-cli/src/models/   The `anima model` commands and their MCP tools
contracts/compute/
├── model-work.md       The model work types and the reports of the daemon (L1-3)
├── model-request.md    The model address, the Anima fields of /v1/models, the Anima-Node header (L1-10)
└── block-contract.md   Level 2: block operations and the hidden-state byte layout
blocks/                 Level 2: MlxBlock and TransformersBlock (Python)
apps/client/src/routes/ models/, chat/, compute/ (later delivery)
link/                   The path from one device to a different device, after the spike L1-12
```

The program that holds the model address (RTR-001) gets its folder in the contract of task L1-10.

- **REPO-C-001.** The compute domain is under `fleet/` (REPO-E-001).
- **REPO-C-002.** The Python block adapters need their own gates: ruff, a strict type check and pytest. Add them to the gates in AGENTS.md before C6 starts.
- **REPO-C-003.** If the Shard project accepts the block adapters, keep them in Shard and remove `blocks/` from Anima (OD-C4).

## 14. Runtime research summary

Research date: 2026-11-06. Each runtime was checked against its repository and documentation.

| Runtime | Licence | Backends | Cross-machine split | Block adapter | Role in Anima |
| --- | --- | --- | --- | --- | --- |
| llama.cpp | MIT | CUDA, HIP, Metal, Vulkan, SYCL, CPU | RPC, one site, no authentication | Hard (fork) | Default model server; Level 2 single-site pool |
| MLX-LM | MIT | Metal; CUDA (new); CPU | MLX distributed, Mac only | Easy to moderate | Mac model server; `MlxBlock` |
| vLLM | Apache 2.0 | CUDA, ROCm, XPU, CPU; Metal by plug-in | Yes, same runtime, fast link | Hard (fork) | NVIDIA model server when the model fits |
| Transformers | Apache 2.0 | CUDA, ROCm, MPS, XPU, CPU | torch.distributed, fast link only | Moderate | `TransformersBlock` |
| KTransformers | Apache 2.0 | CUDA with CPU experts | No | Not practical | Large MoE on one large-memory node |
| ExLlamaV3 | MIT (TabbyAPI AGPL) | CUDA; ROCm (preliminary) | No | Hard (fork) | Optional NVIDIA model server |
| SGLang | Apache 2.0 | CUDA, ROCm, XPU, CPU; MLX (immature) | Yes, same runtime, fast link | Hard (fork) | Router design reference |
| LMDeploy | Apache 2.0 | CUDA, ROCm | Tensor split over Ray | Not practical | Router design reference |
| LocalAI | MIT | All, through other runtimes | Wraps llama.cpp RPC; own P2P overlay | Not possible | SmartRouter design reference |
| Jan | Apache 2.0 | Through llama.cpp and MLX | No | Not possible | Daemon supervision reference |
| TensorRT-LLM | Apache 2.0 | CUDA (GeForce best-effort) | Yes, data-centre links | Not practical | Not used |
| LM Studio | Closed | Through llama.cpp and MLX | No | Not possible | Not used (terms forbid change and service use) |

Findings:

1. For Level 1, three runtimes cover all hardware: MLX-LM on Macs, vLLM on NVIDIA when the model fits, and llama.cpp everywhere else.
2. No runtime splits one model across different runtimes. Each cross-machine mode needs one runtime on all nodes and a fast link.
3. llama.cpp RPC is the only ready split across different backends. It works at one site only.
4. A split across runtimes and sites needs the Anima framework of Section 10.3.

## 15. Open decisions

Each open row is one question that the operator can answer in one line. The last cell is the recommendation, or the result with its ruling (PLN-021, PLN-023). The rows are in the order of their numbers. R-165 (operator, 2026-11-18) decided OD-C6 to OD-C11. R-717 (2026-12-04) decided OD-C1. Open are OD-C3 and OD-C4 (Level 2, parked), and OD-C27 (R-380, 2026-11-22). R-386 (2026-11-22) decided OD-C26. R-474 decided OD-C29. R-478 decided OD-C30. R-537 decided OD-C31. OD-AI1 of [ai-direction.md](../proposals/ai-direction.md) blocked task L1-10; R-465 decided it.

| Number | Question | Options | Blocks | Recommendation |
| --- | --- | --- | --- | --- |
| OD-C1 | What is the hardware of each compute node? | The operator fills in the table of Section 15.1. Or: the operator approves task L1-1 first, the daemon reports the values, and the operator confirms the table that the hub shows. | L1-6, L1-8 (the first runtime and the first model of each machine). It does not block L1-1 to L1-5. | Decided (R-717, operator, 2026-12-04: "A for OD-C1"): the hub is the source of the hardware of each machine (`anima capability list`, task L1-1); Section 15.1 keeps the reading of 2026-12-04; the switch "takes work" of each machine sets which one serves models (CMP-002). Before: open for the values that are missing (R-165, 2026-11-18) |
| OD-C2 | One daemon binary or two? | — | Nothing | Decided (R-084, operator, 2026-11-07, and R-166, operator, 2026-11-18; the name by R-126): one daemon on each machine. It gives the metrics and later does the compute work (R-084), and the collector of the extensions plan is a part of the same `anima-daemon`, not a separate program (R-166, OD-E2, COL-001). Thus CAG-001 makes no second binary. The recommendation of version 0.2, to keep `anima-daemon` separate from a program `anima-collector`, does not apply. What the daemon is permitted to do for a model is OD-C9. |
| OD-C3 | Level 2, parked: which tolerances does the conformance test use? | No answer is necessary before phase C4. | C6 only | Set them from the C4 measurements (RNG-032). |
| OD-C4 | Level 2, parked: are the block adapters offered to the Shard project first? | Yes, and `blocks/` in Anima only if Shard does not accept them. Or: always in `blocks/`. | C6 only | Yes: offer them to the Shard project first. Keep them in `blocks/` only if Shard does not accept them. |
| OD-C5 | Where is the router? | — | Nothing | Decided (R-131, operator, 2026-11-17: "I like B"). A model request goes directly from the computer of the caller to the compute node. The Anima program on the computer of the caller listens on the loopback address and asks the hub which node has the model. The hub keeps the list of models and the record of use. It does not carry the request or the answer. This is the path of OD-E11 of the extensions plan. It needs a path from one device to a different device through the link. That path is not built and not verified: a spike must prove it before the plan depends on it (task L1-12). Version 0.3 changed Sections 2, 6 and 9 to this design. The recommendation before the ruling was: the router in the hub on the VPS (OD-9), with a second router at the home site if the delay is too high. |
| OD-C6 | Until the vault exists, are the conversations of the Chat page kept only on the client device? | Yes. Or: no Chat page before the vault. | L1-21 only | Decided (R-165, operator, 2026-11-18, through the orchestrating session: "go with A"): yes. On the client device until the vault exists (extensions plan, Section 2.4). Then they are kept sealed on the hub, so that all clients see them. |
| OD-C7 | Is the model address only `http://127.0.0.1:<port>` on each computer, with no name `ai.anima.ing`, no DNS record and no certificate? | (a) Yes, the loopback address only. (b) Also a name `ai.anima.ing`: then say what it resolves to; a name for a loopback address needs a public DNS record and gives no certificate that a client trusts without more work. | L1-10 (the contract names the address) | Decided (R-165, operator, 2026-11-18, through the orchestrating session: "go with A"): yes, (a). The model address is only the loopback address of each computer, with no name `ai.anima.ing`, no DNS record and no certificate. RTR-003 is withdrawn, and the DNS token and the DNS record of KEYS-C are not necessary. The recommendation of version 0.2 was: VPN only, with Headscale DNS and a DNS-01 certificate. |
| OD-C32 | When the operator rotates the model key (RTR-004), what does a caller that still sends the old key see? | The hub keeps the model key as an operational key of K-E5 Section 2, named `model-key`; the hub makes each value (32 random bytes), and the operator never types one. Each model address gets the key from the hub with its own credential (model-request.md Section 3), holds it in memory only (no file, no key store), and asks for the current version at each contact with the hub, at most 60 seconds apart. `anima model key show` prints the key to a signed-in operator so that they can paste it in a tool; `anima model key rotate` and `anima model key revoke` change it; there is no MCP tool (MCP-004). K-E5 gives no overlap (R-147): the hub gives a superseded version no more. (a) No overlap: each model address refuses the old key with `key_wrong` from its next contact with the hub, at most 60 seconds after the rotation. (b) One hour of overlap for the model key only: each model address accepts the old key and the new key until one hour after the rotation, then refuses the old key with `key_wrong`; an answer to a request with the old key has the header `Anima-Key-Ends: <time>`; a model address that starts in that hour accepts only the new key; `revoke` ends the key at once, with no overlap. (c) As (b), but the operator gives the overlap at each rotation, 0 to 24 hours. | L1-9, and through it L1-11 | Decided (R-539, operator, 2026-11-28): (b). The text is in Sections 3.1 and 11 of model-request.md. |
| OD-C8 | Does a machine serve models by the one switch "takes work" (USE-004), with no second switch for compute? | (a) One switch. A machine that takes work serves the models that the operator pulled to it, within its device policy; a machine with no model serves nothing. (b) A second switch for compute, off by default on a client computer (the text of version 0.2). | L1-5 | Decided (R-165, operator, 2026-11-18, through the orchestrating session: "go with A"): yes, (a). One switch, "takes work" (USE-004), which is on by default on each hub (R-160, which confirms OD-W10). No second switch for compute. A machine serves only the models that the operator pulled to it. CMP-002 has this text. The recommendation of version 0.2 was: off by default. |
| OD-C9 | Can `anima-daemon` do model work on its machine (install a runtime, pull a model, start and stop a model server) as a fixed list of work types that it asks the hub for? | (a) Yes, now, as narrow work types of their own, which the work route of task W1 takes over later (the pattern of `agent_install`, R-153). (b) Yes, but only after the work route of W1 is built. (c) No: the operator installs each runtime by hand, and the daemon only reports. | L1-3, L1-6, L1-7 and each task after them: most of Level 1 | Decided (R-165, operator, 2026-11-18, through the orchestrating session: "go with A"): yes, (a). The model work types of CAG-003 join the fixed list of work types of the work route (R-160). This is one more exception to MET-002. The daemon still listens on no port (MET-020) and takes only work of the list (CAG-004). The contract (task L1-3) and its security review come before code. |
| OD-C10 | When a request names no machine, or a pull names no variant, can Anima select one by a fixed rule that it shows? | (a) Yes. Variant: the highest quality that fits (PULL-002). Machine: a node with a loaded copy first, else the node with the most free memory; no scores (RTR-034 waits). (b) No: the request is refused with the list of the choices, and the caller names the machine and the variant. | L1-10; the automatic part of L1-7 | Decided (R-165, operator, 2026-11-18, through the orchestrating session: "go with A"): yes, (a). Variant: the highest quality that fits (PULL-002). Machine: a node with a loaded copy first, else the node with the most free memory; no scores (RTR-030). Anima never selects the model (SEL-004) and never replaces a machine that the caller named (RTR-014). |
| OD-C11 | Does Level 1 build the path between devices for the link only (the hosted hub), and not for a hub on the VPN? | (a) The link only. (b) The link and the VPN (ACL rules with `tag:compute`, each change with VPS-005). | L1-13 | Decided (R-165, operator, 2026-11-18, through the orchestrating session: "go with A"): yes, (a). Level 1 builds the path between devices for the link only. A hub on the VPN gets no task in Level 1; SEC-C-004 keeps its rule. |
| OD-C12 | In stage 2, are the conversations of the full chat page sealed on the hub (Class B, with the data key of the chat), so that each client sees them, while CHAT-006 holds until the vault exists? | Yes. Or: they stay on each client device for ever, with an export only. | CH10 | Decided (R-197, operator, 2026-11-18, first-hand): "OD-C12: yes, seal conversations on the hub in stage 2." |
| OD-C13 | Is the full chat page built in two stages (stage 1 on the client with no vault; stage 2 with the vault, retrieval, members and shares), after task L1-21, with tasks of its own (CH0 to CH12)? | Yes. Or: one stage after the vault. Or: in task L1-21. | CH1 to CH12 | Decided (R-197, operator, 2026-11-18, first-hand): "OD-C13: yes, two stages after L1-21 with tasks CH0 to CH12." |
| OD-C14 | Does the Chat page use only the models of the model address, with no cloud provider? | Yes. Or: also the providers of the model gateway (extensions plan Section 4.15). | CHAT-013 | Decided (R-197, operator, 2026-11-18, first-hand; against the recommendation): "OD-C14: no, also allow the model gateway's cloud providers." See CHAT-013 and CHAT-039. |
| OD-C15 | Does the model address add `/v1/embeddings` for a validated embedding model, so that document retrieval can work? | Yes. Or: no retrieval; the whole text of a document only. | CH8, CH9 | Decided (R-197, operator, 2026-11-18, first-hand): "OD-C15: yes, add /v1/embeddings at the model address." |
| OD-C16 | When a hub has members, does each member have conversations that an owner or an admin cannot read? | Yes. Or: an owner can read each conversation. | CH11 | Decided (R-197, operator, 2026-11-18, first-hand): "OD-C16: yes, an owner or admin cannot read a member's conversations." |
| OD-C17 | Is sharing a read-only copy to a member of the same hub only, with no public link? | Yes. Or: also a link for a person outside the hub. | CH11 | Decided (R-197, operator, 2026-11-18, first-hand): "OD-C17: yes, read-only shares to members of the same hub only, no public link." |
| OD-C18 | Does no MCP tool read or change the conversations (CHAT-036)? | Yes, no MCP tool. Or: a read tool for the list of titles only. | CH10 | Decided (R-197, operator, 2026-11-18, first-hand; against the recommendation): "OD-C18: no, add a read tool for the list of titles only." See CHAT-036. |
| OD-C19 | Are two models side by side out of the first version? | Yes, later. Or: in stage 1. | Nothing | Decided (R-197, operator, 2026-11-18, first-hand; against the recommendation): "OD-C19: no, side by side in stage 1." See CHAT-038. |
| OD-C20 | Are web search, code execution and tools (MCP, OpenAPI) out of the Chat page? | Yes. Or: tools with a grant for each tool. | Nothing | Decided (R-197, operator, 2026-11-18, first-hand; against the recommendation): "OD-C20: no, allow tools with a grant for each tool." See CHAT-040 to CHAT-045. |
| OD-C21 | When are tools in the chat built: in their own stage after stage 1 and the security review (CH15), with the grants for each member after stage 2? | Yes. Or: in stage 1. Or: only after stage 2. | CH15 to CH19 | Decided (R-205, operator, 2026-11-18, 23:45 PT, first-hand; against the recommendation): "OD-C21: tools in stage 1." See CH15 to CH19 (stage 1) and CH20 (stage 2). |
| OD-C22 | Must each model runtime run in an isolation that denies each thing by default (SF-299, MW-P9 of `contracts/compute/model-work.md`)? | (a) Yes: on macOS a `sandbox-exec` profile, on Linux Landlock and seccomp or `bubblewrap`; a start with no isolation fails. Pro: a fault of a model parser cannot read the daemon token, the configuration or `~/.ssh`. Con: more work in L1-6, and a profile to keep for each runtime. (b) A separate user of the system for the runtimes. Pro: strong limits of the system. Con: an install that needs an administrator, and folders shared between two users. (c) Accept the risk and record it. Pro: no work. Con: a model file from the hub can take the account of the user. | L1-6, L1-7 | Decided (R-346, operator, 2026-11-20, relayed): against the recommendation; the stricter form stays a setting at the machine, off by default. |
| OD-C23 | How does a machine check model files when the hub gives the SHA-256 (SF-301, MW-P7)? | (a) The fetch process also checks the hash that Hugging Face publishes for the file at that commit. Pro: a hub that is taken over cannot give its own file under an approved name. Con: one more request, and a file that is not an LFS file is checked against the hub only. (b) A list or a lowest age of a commit (for example 7 days) at the machine. Pro: a new malicious commit waits, and others can find it first. Con: a new model is usable only after the wait. (c) Accept the hub value. | L1-7 | Decided (R-339, operator, 2026-11-20, relayed): against the recommendation; the stricter form stays a setting at the machine, off by default. |
| OD-C24 | Is `mlx-community`, an open organisation, in the default list of approved organisations of a machine (SF-302, MW-P8)? | (a) No: the default is `unsloth` only, and the owner adds more at the machine. Pro: the smallest default. Con: a Mac needs one step before the first MLX model. (b) An allow-list of organisation and repository. Pro: exact. Con: a step for each model. (c) Keep it, with the controls of OD-C22 and OD-C23. Pro: MLX works at once. Con: each member of that organisation can publish a file that a machine loads. | L1-7 | Decided (R-342, operator, 2026-11-20, relayed): against the recommendation; the stricter form stays a setting at the machine, off by default. |
| OD-C25 | Which model work can an API key or an AI agent ask for (SF-312, MW-P6)? | (a) Only `model_report`, `server_stop`, `model_unload` and `model_drain`; a pull, an install, a start, a load and a measure need a person. Pro: an agent cannot fill a disk or run new files. Con: an agent cannot set up a model by itself. (b) Each type, with a limit of bytes of pull for each day. Pro: agents can do the work. Con: the limit is the only control. (c) Each type, with the MCP state of the tool, as R-153. Pro: the same as `agent_install`. Con: the widest. | L1-6, L1-7 | Decided (R-326, operator, 2026-11-20, relayed): against the recommendation; the stricter form stays a setting at the machine, off by default. |
| OD-C26 | What may Anima copy from LM Studio and Unsloth Studio (R-380)? Decided by R-386 (2026-11-22): options (a), (b) and (c), with its limits (1) to (6); [rulings.md](../rulings.md) owns the limits. | Facts: LM Studio's app is closed source; its terms (https://lmstudio.ai/app-terms) permit personal or internal business use, call its structure, organisation and source code trade secrets, and forbid decompiling or extracting. Its `lms` command line and `lmstudio-js` are MIT (https://github.com/lmstudio-ai/lms), usable with their notices. Unsloth's LICENSE (https://raw.githubusercontent.com/unslothai/unsloth/main/LICENSE) puts `studio/*` and `unsloth_cli/*` under AGPL-3.0 and the library under Apache-2.0: Studio code ported into Anima would make the combined work AGPL, with its network clause. | L1-19, L1-20, L1-21 | **Decided (R-386, operator, 2026-11-22):** Result: R-386. The first recommendation (the design of Unsloth Studio only) and the fact that a port of Studio code would make Anima AGPL are superseded: anima.ing is already AGPL-3.0-or-later. |
| OD-C27 | How does a coding agent of Anima Code reach a local model (R-380)? Decided by R-385 (2026-11-22). | (A) Codex first. (B) Claude Code first. (C) Both, through one model address that serves `/v1/messages` and `/v1/responses`, natively or translated. (D) Neither yet. Facts: Claude Code needs the Anthropic Messages API, set with `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN` and `ANTHROPIC_MODEL`, and Anthropic does not support routing it to models that are not Claude (https://code.claude.com/docs/en/llm-gateway); llama-server, vLLM, LM Studio and Ollama serve `/v1/messages` natively, MLX does not. Codex CLI supports `model_providers` in `config.toml` and needs the OpenAI Responses API (Chat Completions removed early 2026); LM Studio supports it, the support of llama-server is being fixed. Both need tool calling and a long context. Owners: the model address is L1-10 and L1-11; the provider entry in the Code picker and the `models` list of the runner are the work of the runner session (proposed, not agreed). Security: loopback or a node of the same account only, the model key (L1-9) as the bearer, no vendor key sent. | The local models in the Code picker | **Decided (R-385, operator, 2026-11-22):** (C), both programs, built in steps; [rulings.md](../rulings.md) owns the steps. The recommendation before it: (C) in steps, `/v1/messages` first. |
| OD-C28 | How does a model that Ollama, Unsloth or the Hugging Face cache already has on a node become a copy of Anima (PULL-012, R-443)? | (a) Copy in (Recommended): the daemon computes the SHA-256 of each file, the hub checks each value against the file list of the approved repository at a revision, and the daemon copies the file into `copies/<copy>/` by the rules of K11 Section 7, as a pull with a local source. The copy is the same as a pulled copy, and the disk holds the file two times until the operator removes it from the other tool. (b) Use in place: the copy points at the file of the other tool. No second disk use, but the other tool can change or delete the file, the user of that tool can write it, and the checks of K11 Section 2.2 and Section 7 do not hold. (c) Hard link where the file system permits it, else (a). A model of Ollama has blobs named by SHA-256 and a manifest, not the file names of the repository; a model with no repository of an approved source (for example a model that the operator made) cannot pass the check of (a). | L1-22 | Decided (R-444, operator, 2026-11-23: "do whatever unsloth does"): as Unsloth Studio does, (b) use in place. Unsloth Studio finds the models of the Hugging Face cache (`~/.cache/huggingface/hub`), LM Studio and Ollama (`OLLAMA_MODELS`) by itself, and the operator can add other folders. Thus the daemon reads these folders and the folders that the owner of the machine names at the machine (Section 10.1), and uses each file where it is, with no copy. The contract K11 must be changed first (Sections 2.2, 7 and 11): what the daemon checks before it loads a file that it does not own (at least the size and the SHA-256 at each load, so that a file that changed is refused), and the state of such a copy. |
| OD-C29 | Which rules govern model cleanup and work order when one K10 claim advertises models and agent threads? | K11 §3 exempts model cleanup from `switch_off` and puts model work in its own priority order. K10 §6.5 allows only `agent_thread` when threads are on and work and applications are off. It also retains container priority in a mixed claim. | L1-5 model work hand-out | Decided (R-474, operator, 2026-11-28). The five advertised K11 exceptions may run with work off on a mixed thread/model claim. Keep all-three-off 204 and the hub work block. Use the combined priority in K10 §6.5 and K11 §3. |
| OD-C30 | At the load of a found copy (PULL-012, K11 Section 2.3), does the daemon read each whole file again for its SHA-256? The probe on `pop-os` (2026-11-23; row L1-22) measured 80 seconds for a file of 18 GB and 106 seconds for one of 20 GB, and the same again at each load. | (a) Yes, each load (the text now). Pro: a change of the file is always found. Con: each load of a large model waits one to two minutes more, with the disk busy. (b) At each load compare the size, the device, the inode and the modification time with the record, and read the whole file only when one of them changed. Pro: a load is as fast as for a pulled copy. Con: a program of the same user that writes the file and sets its time back is not found; that program can already change each file of the user. (c) As (b), and also read the whole file again in the background once each day. Pro: such a change is found within a day. Con: the disk is busy once each day for each found copy. | L1-8 (the load of a found copy) | Decided (R-478, operator, 2026-11-28): (b). A load reads a file of a found copy again only when its size, device, inode or modification time is not that of the record. Built on `compute/l1-6d` in the check of the daemon (`model/found.rs`). |
| OD-C31 | Are CHAT-008 to CHAT-045 approved as the Chat mode of the Code page (Section 8.0, R-538), with the tasks CH1 to CH20 of Section 12.5? | (a) Yes, all, in the two stages of R-197. (b) Yes, stage 1 only (CH1 to CH7, CH13 to CH18); stage 2 later. (c) No, not yet. | CH0 and each CH task | Decided (R-537, operator, 2026-11-28): (a), all, in the two stages of R-197. |
| OD-C33 | How does a clean machine get approved sources under CAG-008? | (a) Use defaults from the signed release if the local file is absent. (b) Require manual configuration. | C3-INSTALL | Decided (a), R-888. Keep explicit overrides and an empty list authoritative. |
| OD-C34 | When can a third machine participate in a pool? | (a) After the C4 review and a separate ruling. (b) Keep the two-device limit indefinitely. | C5-MULTI | Decided (a), R-888. R-879 covers two devices only. |
| OD-C35 | How does the running daemon enforce changes of Hub policy between claims? | (a) Use a short-lived, versioned policy grant refreshed over the authenticated work route. (b) Require a fresh Hub decision for every start. | C3-POLICY | Decided (a), R-888. Bound expiry by the drain deadline. Refuse new work on expiry. The local switch always applies. |

### 15.1 The hardware table of OD-C1

Decided (R-717, operator, 2026-12-04: "A for OD-C1"). The hub is the source of the hardware of each machine:
`anima capability list` and its MCP tool give the values that each daemon reports (task L1-1). This section does not copy
them (PLN-016). The switch "takes work" of each machine sets which one serves models (CMP-002).

The reading of 2026-12-04, a record only (`anima capability list`; each machine is at the site "Link"; the daemon reports
no chip variant, no GPU model and no "always on"):

| Machine in Anima | Memory | GPU memory | Usable backends | Power |
| --- | --- | --- | --- | --- |
| Stephen's MacBook Pro (Apple silicon, macOS 27.3) | 48 GiB, unified | 36 GiB usable (the default share) | Metal, CPU | Mains |
| Stephen's MacBook Pro (2) (Apple silicon, macOS 27.0.1) | 32 GiB, unified | 21.3 GiB usable (the default share) | Metal, CPU | Mains |
| `pop-os` (Pop!_OS 24.04, x86_64) | 94 GiB | 24 GiB | CUDA, Vulkan, CPU | Mains |
| `framework` (Linux, x86_64) | 62 GiB | Not reported | ROCm, Vulkan, CPU | Mains |
| `bazzite` (Linux, x86_64) | 62.5 GiB | 8 GiB | CUDA, Vulkan, CPU | Mains |
| `anima-node-bd24` (Linux, x86_64) | 11.5 GiB | None | CPU | Battery |

The table of 2026-11-18 named three machines: two Macs with 32 GB and 48 GB, and `pop-os` with an NVIDIA A6000. Its daemon
reports 24 GiB of GPU memory, not the 48 GB of an A6000, so that note is withdrawn.

The hosted hub is not in this table: the hub never runs a model (CMP-010). A rented computer or GPU is in [cloud-machines.md](../proposals/cloud-machines.md), not here.
