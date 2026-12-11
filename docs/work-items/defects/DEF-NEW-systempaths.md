# DEF-NEW-systempaths: the local terminal of the administrator accepts a container with `systempaths=unconfined`

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-systempaths |
| Kind | Defect |
| Owner | [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) HOST-024 (task H12); [security-findings.md](../../security-findings.md) SF-408 |
| Serves | Row 4.9 of the work plan (hosted applications) |
| Version | 1.0 |
| Date | 2026-12-10 |
| Origin | Found by the security re-read of the H12 contract corrections (2026-12-10, the High finding about `systempaths=unconfined` in "Re-read of the corrections (2026-12-10)" of `security-findings.md`, on the branch `hosted/h12-contract-reread`, commit `7886fdf22`; not on `dev` at this date). Reproduced on Docker Engine 29.9.2. Not a GitHub issue (PLN-012). |

## Cause

Read in the code of `dev` at `19573b37e`.

- The local terminal of the administrator (`crates/anima-applications/src/control/terminal/inspection.rs`) decides that a container is isolated from the fields of `docker container inspect` that its format names: `Privileged`, `CapAdd`, `Devices`, `DeviceRequests`, `DeviceCgroupRules`, `VolumesFrom`, the namespaces, `NetworkMode`, `IpcMode`, `SecurityOpt` and the mounts.
- `docker run --security-opt systempaths=unconfined` does not keep the option in `SecurityOpt`. The engine writes `HostConfig.MaskedPaths` and `HostConfig.ReadonlyPaths` as two empty lists, and then masks no path and mounts no path of `/proc` read-only. Each field that the format names passes.
- When the user of the container is root, the shell can write `/proc/sys/kernel/core_pattern` (a value that starts with `|` makes the kernel of the machine run a program as root at the next crash) and `/proc/sysrq-trigger` (stop or restart the machine). That is the effect of SF-408.

## Correction

On the branch `fix/terminal-systempaths`:

- [x] The format reads `HostConfig.MaskedPaths`, `HostConfig.ReadonlyPaths`, `HostConfig.Annotations` and `HostConfig.Cgroup`. `isolated()` refuses the container (the refusal "more rights", `Error::Isolation`) unless both lists are present and hold at least the required paths below, `Annotations` is absent or empty, and `Cgroup` is empty. A missing list is refused: the engine writes both lists when it creates a container that is not privileged.
- [x] Required in `MaskedPaths`: `/proc/acpi`, `/proc/asound`, `/proc/kcore`, `/proc/keys`, `/proc/latency_stats`, `/proc/sched_debug`, `/proc/scsi`, `/proc/timer_list`, `/proc/timer_stats`, `/sys/firmware`. Docker 29.9.2 also masks `/proc/interrupts` and `/sys/devices/virtual/powercap`. These two are not required: they are the latest additions to the default list of the engine, they only hide readings, and a container keeps the lists from the day that it was made, so a container that an older engine made does not have them.
- [x] Required in `ReadonlyPaths`: the whole default list, `/proc/bus`, `/proc/fs`, `/proc/irq`, `/proc/sys`, `/proc/sysrq-trigger`.
- [x] The CLI of Docker formats this inspection from the raw JSON of the engine, where a missing key is an error and `Annotations` is left out when it is empty, so the format reads `Annotations` with `index`.
- [x] Unit tests in `inspection.rs`, with no Docker: a container made with no option (the lists as Docker 29.9.2 wrote them) is isolated; a container with `systempaths=unconfined` is refused; each required path is needed; annotations and a shared cgroup are refused.
- [x] The Compose rules of the hub (`crates/compose-rules`) cannot make such a container: `security_opt` permits only `no-new-privileges:true`, and `annotations` is not a permitted key. Tests in `tests/values.rs` and `tests/listed.rs` show both refusals.
- [x] Checked by hand on Docker 29.9.2 (2026-12-10) with containers that were made and not started, then removed: the new format gives the two default lists for a container with no option, two empty lists for `systempaths=unconfined`, and `{"x":"y"}` for `--annotation x=y`.

Not in this correction: the same rule in the contract text of K10 Section 6.4.14 and the hosted terminal of task H12, which are not on `dev` (that finding stays open there). The local terminal does not read `Sysctls` or `Runtime`; the contract text of that branch names both, and the change of the local terminal for them is a separate correction.
