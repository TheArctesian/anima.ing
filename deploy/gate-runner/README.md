# The Mac runner of the gates

This folder runs the job `macos` of the workflow `gates` (`.github/workflows/gates.yml`) on a Mac of the
operator, in a new throwaway virtual machine (VM) for each job. It is task B8y of
[projects-and-builds-plan.md](../../docs/plans/projects-and-builds-plan.md), under ruling R-805 of
[rulings.md](../../docs/rulings.md).

| File | What it does |
| --- | --- |
| `build-image` | Makes the base VM `anima-gate-base` one time from a pinned Cirrus Labs image, and runs `prepare-vm` in it. |
| `prepare-vm` | Runs in the base VM: PostgreSQL 17, rustup with the Rust version of `rust-toolchain.toml`, and the runner of GitHub Actions (pinned version and SHA-256). |
| `run-jobs` | The loop: clone the base VM, start it, get a just-in-time runner configuration, run one job, stop and delete the VM. |
| `ing.anima.gate-runner.plist` | The LaunchAgent that keeps `run-jobs` running. |

## The switch

The repository variable `ANIMA_MAC_RUNNER` selects the machine of the job `macos`:

- `on`: the labels `self-hosted`, `macOS`, `ARM64` and `anima-vm`, that is this Mac.
- each other value, or no variable: `macos-15` of GitHub.

While the switch is `on` and this Mac is off line, the job waits in the queue of GitHub. It does not go back to
`macos-15` by itself. Set the variable to `off` when the Mac will be off line:
`gh variable set ANIMA_MAC_RUNNER --body off --repo TheArctesian/anima.ing`.

### The nightly Mac build

A second variable, `ANIMA_MAC_NIGHTLY_RUNNER`, moves only the Mac build of the nightly (the job `build` of
`.github/workflows/nightly.yml`, target `darwin-universal`) to the same labels (R-805, point 5). The Linux
build, the signing of the updater files and the publish stay on GitHub. This job gets the Apple signing certificate and
the Apple notary account: `deploy/bin/nightly-macos` puts them in a temporary keychain of the VM, and the VM is deleted
after the job. As with the gates, the job waits in the queue while the switch is `on` and the Mac is off line:
`gh variable set ANIMA_MAC_NIGHTLY_RUNNER --body off --repo TheArctesian/anima.ing`. The staging qualification calls
the nightly from `main`, so the switch acts only after this change is on `main`.

The switch applies to each run of the workflow `gates`, also when the train, the staging qualification, the release or
the Android release calls it. None of these workflows has a `pull_request` trigger (a test of
`deploy/test/gates-workflow.test.ts` holds this), so no job of a fork reaches the Mac (PRO-070).

## Install

You need a Mac with Apple silicon, macOS 13 or later, about 150 GB of free disk, and the `gh` login of an account that
can administer the repository.

1. Install the tools: `brew tap openai/tools`, `brew trust --formula openai/tools/tart openai/tools/softnet`, then `brew install openai/tools/tart gh` (Cirrus Labs moved tart from `cirruslabs/cli` to `openai/tools`; Homebrew asks to trust a new tap).
2. Sign in: `gh auth login`. Check: `gh api repos/TheArctesian/anima.ing/actions/runners --jq .total_count`
   prints a number. The loop uses this login to ask for each runner configuration.
3. In a checkout of the repository on `dev`, make the base VM: `sh deploy/gate-runner/build-image`. The first run
   downloads the image (about 60 GB). It ends with `build-image: anima-gate-base is ready`. To give the VM a larger
   disk, set `ANIMA_GATE_DISK_GB` (for example `ANIMA_GATE_DISK_GB=200`) for this command.
4. Try one job by hand: `sh deploy/gate-runner/run-jobs --once`, then in a second terminal
   `gh workflow run gates.yml --ref dev --repo TheArctesian/anima.ing` with the switch `on` (step 6). The log
   says `runner ... waits for a job`, then `ended with status 0`, then `deleted ...`.
5. Install the LaunchAgent, from the root of the checkout:

   ```sh
   sed -e "s|@CHECKOUT@|$PWD|g" -e "s|@HOME@|$HOME|g" deploy/gate-runner/ing.anima.gate-runner.plist \
     > ~/Library/LaunchAgents/ing.anima.gate-runner.plist
   launchctl bootstrap "gui/$(id -u)" ~/Library/LaunchAgents/ing.anima.gate-runner.plist
   ```

   The log is `~/Library/Logs/anima-gate-runner.log`. The agent runs only while you are signed in to the Mac.
6. Turn the switch on: `gh variable set ANIMA_MAC_RUNNER --body on --repo TheArctesian/anima.ing`.

## Change or remove

- After a change of `rust-toolchain.toml`, of the image or of the runner pin: stop the agent
  (`launchctl bootout "gui/$(id -u)/ing.anima.gate-runner"`), run `tart delete anima-gate-base` and `build-image`
  again, and start the agent again (step 5). A job also works with an old base VM: rustup then installs the
  new Rust version in the job, which takes longer.
- To remove: set the switch to `off`, run `launchctl bootout "gui/$(id -u)/ing.anima.gate-runner"`, delete
  `~/Library/LaunchAgents/ing.anima.gate-runner.plist`, and run `tart delete anima-gate-base`.

## What each job gets

- A new clone of the base VM. Nothing of an earlier job stays: no build cache, no checkout, no credential.
- One just-in-time configuration of an ephemeral runner. It is given to the VM on standard input and is never in a
  file, an argument of a process of the host or a log (LOG-007). The runner ends after one job.
- The workflow `gates` gives the job no secret and only a read token (PRO-044). The nightly Mac build gets the Apple
  signing secrets of the environment `release`; they live only in that VM.

## Desktop release builders (B8z, R-805)

The following repository variables select one-job VMs when set to `on`. Any
other value uses the existing GitHub-hosted machine. New choices take effect
when the relevant workflow revision runs. An existing job cannot move hosts.

| Switch | Job |
| --- | --- |
| ANIMA_MAC_RUNNER | Mac checks |
| ANIMA_MAC_NIGHTLY_RUNNER | Nightly Mac application |
| ANIMA_LINUX_NIGHTLY_RUNNER | Nightly Linux AppImage |
| ANIMA_MAC_RELEASE_RUNNER | Stable Mac application on main pushes |
| ANIMA_LINUX_RELEASE_RUNNER | Stable Linux AppImage on main pushes |

Use only operator-controlled Macs for the Mac pool. Both Mac application
builds receive signing credentials inside a single-use VM. Keep the Mac
controller and its checkout outside untrusted workspaces. Trial builds,
updater signing, publishing and mobile jobs remain on GitHub. If an entire
pool becomes unavailable, turn off its switches before starting another
run. Offline labels leave already scheduled jobs waiting.

### Linux hosts

Use an operator-controlled x86-64 host with KVM access, QEMU with user
networking, qemu-img, Python 3.10+, curl, systemd user services, 10 spare
logical CPUs, 16 GiB for the guest and 110 GiB free. Use a trusted network.
The guest has outbound networking and no forwarded ports, host shares or
host Docker socket. The guest can reach networks accessible to the host.
Keep sensitive networks isolated from the build network.

1. In `deploy/gate-runner/linux`, run `uv run --with pycdlib==1.14.0 python seed.py`
   to create the NoCloud CD. Transfer the CD, host.py, anima-build.unit
   and install-host to a private staging folder on each host. Run
   `bash install-host` there. On machines with nonstandard tool paths,
   add the qemu-img folder to the unit PATH. Enable user lingering if
   authorized for unattended operation. Verify KVM access survives logout.
2. Verify the Ubuntu daily image SHA-256 against the signed Ubuntu Cloud
   Image checksums when refreshing the date and pins. The guest verifies
   the GitHub runner archive and installs Docker and Rust tooling. Inspect
   startup with `journalctl --user -u anima-build`. Each boot creates a
   separate 96 GiB sparse overlay. The guest shuts down after one job.
3. On the operator Mac with gh, OpenSSL 3+, Python 3 and the Anima CLI
   signed in, run `bash install-controller DEVICE_UUID:/home/USER/.local/share/anima-build`
   with one such argument per device. This installs a user LaunchAgent.
   Every two minutes it checks for new guests via Anima file transfer.
   Each guest supplies a fresh public certificate. The controller returns
   only the encrypted one-job configuration. The matching private key
   exists in guest memory-backed storage. The Mac must be awake and signed
   in, and Anima file access must work, to replenish the pool.
4. Confirm the new `anima-linux-vm` runners are online in GitHub before
   enabling the switches. For maintenance, disable routing and let jobs
   finish. Unload the Mac agent using `launchctl bootout gui/$(id -u)/ing.anima.linux-builders`
   and remove its LaunchAgent plist. On each idle host use
   `systemctl --user disable --now anima-build`, retire the unit, check
   for stale GitHub registrations and remove only that builder's files.
   Preserve any pre-existing linger policy.

## Anima placement pilot for Mac tests (B8fallback, B8placement)

Run these commands from the repository root.

```sh
bun test deploy/test/runner-fallback.test.ts deploy/test/runner-placement.test.ts
bun deploy/gate-runner/pilot/preview.ts
```

The tests use synthetic clocks and disposable databases. The preview reads the
current Anima hub and the GitHub runner list with the signed-in operator's CLI.
It prints counts and a decision only. It uses a temporary account with no
trusted bindings, so the expected destination is GitHub. It cannot dispatch
a job or change a setting. The production switches above keep their meaning.

### Who chooses the host

Run the controller independently of the workstations. Use one durable database
per account for this repository. Keep credentials and database access on the
controller. Authenticate the parent and pin its run, attempt, Mac gate,
source and comparison commits. Never trust a branch to specify eligibility,
runner IDs, timestamps, results or the trusted flag.

- The account starts off. The controller's `setEnabled(true)` includes newly
  discovered and existing eligible hosts. `exclude(deviceId, true)` always wins
  and survives switching off and on. Disabling a host invalidates any pending
  or running local attempt on it. The executor must stop that child.
- Read the hub's Apple silicon build capability and device work settings.
  Require fresh metrics, active work on both sides and no hold, exclusion or
  maintenance. Treat missing, partial or stale inventory as no local capacity.
- Record each disposable guest's ID and authenticated Anima host ID together
  at registration with `registered`. Never derive identity from names or labels.
  Match an online idle guest against the fresh inventory. Each guest ID can be
  used once. A workflow requests the Mac gate without naming any machine.
- Reserve atomically and require admission before checkout. Pass a fresh
  authenticated child identity to each attempt. Recheck policy at admission.
  Keep the required parent check and every sibling gate intact.

### Loss and recovery

Use controller time in milliseconds. Poll `check` even after restart.
A 120-second admission timeout closes local admission before cancellation.
Cancel only the isolated child. Require its terminal cancellation and verified
removal before moving to GitHub. An accepted cancellation request is insufficient.

Send heartbeats more often than the 90-second lease. A silent worker loses
ownership at expiry. Reject its late heartbeat and result even before a poll.
The runner job stays single use under K10 Section 7. Only its parent test request
can start another isolated child. Verify termination of the old child and removal
of the registration, then call `stopped` while the parent is still active.
Restart from the same two commits on a different eligible host or GitHub.
Never resume a partial workspace. The third lost lease, loss of a hosted
worker, a failed test or missing cancellation proof after 120 seconds fails
the gate. Parent cancellation is final. Never replay signing or publication.

### Private integration trial (B8live)

The [live trial](live/README.md) connects the controller to an isolated
repository with single-use registration, per-account controls, admission and
cancellation. The simulation above has a two-minute cancellation window.
The trial keeps the 120-second pickup and 90-second lease limits but permits
eight minutes to verify terminal cancellation, removal and replacement.
The [GitHub cancellation procedure](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-cancellation)
can take five minutes when a machine disconnects. Neither the preview nor
the trial routes any job from the production repository.
