# Disposable Mac dispatch trial

B8live is isolated from production. It accepts only the private trial repository,
its numeric ID, the reviewed workflow commit and a single Mac test. The controller
does not publish, sign, check out application code or change the release switches.
The trial repository contains only the workflow in this directory. It has a
read-only job token. Its smoke test compiles and runs a tiny C program.

## Operation

Use a trusted controller independent of the Macs. It needs Bun, OpenSSL, a
personal Anima login and GitHub access to the private trial repository.
Run these from the repository root.

1. In Account settings, choose Manage under Mac test builders. The switch
   includes newly eligible machines. A device exclusion survives turning
   the account off and on. The CLI equivalents are `anima job mac-test-builders`
   and `anima job set-mac-test-builders true`. Exclude a machine with
   `anima job set-mac-test-builders false --device-id <id>`. These settings
   require a personal login. Missing hub support leaves Mac placement off.
2. The Apple silicon daemon needs a signed-in HTTPS connection, local work
   permission, the trial repository on its local allowlist, Homebrew Tart,
   system Python 3 and the reviewed anima-gate-base image. A supervised helper
   advertises a one-time challenge in the device home. The controller returns
   that challenge over Anima file transfer to request one VM. The VM creates
   its own key. Only its certificate goes to the controller. An exclusive lock
   prevents overlapping helpers. On restart the helper checks its exact guest
   marker before removing interrupted work.
3. Run `bun deploy/gate-runner/live/run.ts smoke` on the controller. There is
   no host argument. Anima checks capabilities, work policy, freshness and
   account exclusions. It reads the guest offer over Anima, registers one
   uniquely labelled runner and sends the encrypted configuration to that
   device only. GitHub takes the job when no eligible worker is available.
4. Use `failure` in place of `smoke` to verify a real assertion failure.
   The command must fail without a second dispatch. The `interrupt` scenario
   holds the admitted worker after compilation for a controlled VM loss.
   Use only a fresh disposable guest. Do not stop the Mac or its regular runner.
5. Disable the trial switch after testing. Verify the repository has zero
   runners and no active runs, and that the trial clones are gone. Keep the
   private workflow history for review.

## Boundaries

The trial caps each account journal at 24 dispatch intents and each job at
five minutes. A lost dispatch response triggers a lookup by random ticket,
never a blind retry. Only the approved run ID receives a read-only admission
marker for its pinned commit. A rerun cannot reuse the marker. Terminal success
requires the current lease owner, matching job and verified run conclusion.

Each guest serves one test only. Its encrypted envelope and private key are
discarded with the clone. A disconnected guest cannot renew ownership from a
late result. A machine that goes completely offline may prevent verification of
its removal. Fail closed in that case. A human cancellation, exclusion, failed
test or expired budget must never trigger a fresh run.

The hub stores the personal switch and exclusions. The trial rechecks them
before admission and during local runs. The original loopback UI is a local
simulation only and cannot grant live consent. A controller outage stops supervision. The child has
a hard timeout and the journal prevents a blind redispatch. Review an interrupted
controller's job and runner records before starting a new request.
