# DEF-NEW-conductorrestart: a cancelled self-restart of the merge-train conductor leaves a train with no step for about 50 minutes

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-conductorrestart |
| Kind | Defect |
| Owner | [rulings.md](../../rulings.md) R-252 (the merge train of `dev`); [AGENTS.md](../../../AGENTS.md#development-and-release-branches), "Development and release branches" and "Gates"; [quality/README.md](../../../quality/README.md#the-merge-into-dev-the-merge-train-r-252), "The merge into `dev`: the merge train (R-252)". The code is [merge-to-dev.yml](../../../.github/workflows/merge-to-dev.yml), [merge-to-dev.sh](../../../.github/workflows/merge-to-dev.sh) and [train.ts](../../../quality/bin/train.ts) |
| Serves | No single row of Section 4 of the work plan: the merge train lands the work of each row |
| Version | 1.0 |
| Date | 2026-12-19 (UTC) |
| Origin | Seen by the coordinator of the Hosting sessions on 2026-12-19 (UTC), while the Hosting branches waited for a train. The run lists of the workflows `merge-to-dev` and `gates` were read with `gh run list` on 2026-12-19 at about 06:30 UTC, and the log of the run 50434039743 with `gh run view --log`. No workflow was changed. Not a GitHub issue (PLN-012). |

## What was seen

All times are UTC, 2026-12-19.

- The conductor built the train `train/be40477b-20261219t020655` at 02:06:55. Its base was `dev` at `be40477b9`, the commit that records R-912 and that went straight to `dev` (commit time 01:48). The name of a train gives its base and the time it was built (`trainName` in `quality/src/merge/train.ts`).
- While its gates ran, `dev` moved to `d397965d5` ("Merge origin/hosted/app-cloud-fallback into dev", commit time 02:51). That change is not only documents, so R-260 cannot carry the train over.
- The gates of the train passed at 03:18:08 (run 50429767940 of `gates`, event `workflow_dispatch`). No run of `merge-to-dev` started then: the comment at the top of `merge-to-dev.yml` says that GitHub sends no event when the gates of a train end, so a running step of the conductor must see the result. No step of the conductor ran from 03:01:24 to 03:52:41 (see below). The next train has the base `d397965d` in its name, so at 03:53 `dev` did not hold the commit of this train: it did not land.
- The run 50434039743 (event `workflow_run`, 02:50:42 to 03:01:23) did a step each minute ("the train ... is on the way") and then started the workflow again at 03:01:19 (`gh workflow run merge-to-dev.yml`, the last command of `merge-to-dev.sh`).
- While that run ran, more runs of the workflow were made. Each of the first four ended `cancelled` soon after the next one was made:
  - 50434237254 (event `workflow_run`, made at 02:52:44, cancelled at 03:01:15);
  - 50435055352 (event `workflow_run`, made at 03:01:14, cancelled at 03:01:20);
  - 50435063589 (event `workflow_run`, made at 03:01:19, cancelled at 03:01:22);
  - 50435066256 (event `workflow_dispatch`, made at 03:01:20, cancelled at 03:01:23): the self-restart.
- The last of them, 50435070351 (event `workflow_run`, made at 03:01:22), ended `skipped` at 03:01:24: its job condition was false.
- The clock (`7,27,47 * * * *`) started no run at 03:07, 03:27 or 03:47. The run list holds no run of the event `schedule` made between 00:26 and 05:38.
- The next run, 50440071395 (event `workflow_run`), came at 03:52:41. The next train, `train/d397965d-20261219t035300`, has the time 03:53:00 in its name, so this run most likely built it. Its log was not read. The gates of that train passed at 04:58:09 (run 50440527731).
- Thus from 03:01:24 to 03:52:41, about 50 minutes, no run of the conductor existed, and a train whose gates had passed waited. Only the end of the gates of a branch push, or a start by hand, could start the next step.

Two more facts from the same run list:

- The run 50432742685 (event `workflow_dispatch`, 02:37:39) ended with `failure` at 02:50:54. A pending `workflow_run` run (50434039743) went on. Its log was not read.
- The 15 latest runs of the event `schedule` (2026-12-15 08:33 to 2026-12-19 05:38) are about 4 in each day, against 72 in each day in the cron `7,27,47 * * * *`. 12 of the 15 ended `cancelled`.

## Cause (analysis from the code and the run list; not proven)

- The workflow has the concurrency group `merge-to-dev` with `cancel-in-progress: false`, at the level of the workflow. GitHub keeps at most one running and one pending run in a group. A new run of the group cancels the pending run and takes its place. The cancellations at 03:01 above agree with this: each run was cancelled soon after the next run was made. The run list does not say what cancelled them.
- `merge-to-dev.sh` starts the next run while its own run still runs, so the self-restart waits as the pending run. Each later run of the workflow cancels it.
- The workflow starts on each completed run of `gates` (`workflow_run`), and only the condition `if:` of the job filters the event. A run whose job is skipped still entered the group at the level of the workflow. So it can cancel a pending self-restart and then do nothing. This agrees with the runs 50435066256 and 50435070351. Which run of `gates` started 50435070351 was not read.
- The clock is the fallback for a lost start. GitHub can delay a run of the event `schedule` under load, and can drop it (GitHub documentation of the event `schedule`). A scheduled run that GitHub makes is also a pending run that a later run can cancel. The run list agrees: few scheduled runs, and most of them cancelled.
- The train did not land because its base had moved. `land` in `quality/src/merge/train.ts` moves `dev` to a train only when `dev` did not move, or when R-260 carries a change of documents over; `d397965d5` is not only documents. No log of the step that saw the result of the train was read.
- `merge-to-dev.sh` has `set -eu`. When `bun quality/bin/train.ts` fails, the script ends before `gh workflow run`, so a failed step also starts no next run.

The effect: after a cancelled self-restart, the conductor wakes only at the next branch push whose gates pass, or at a start by hand. A train whose gates passed waits, and so does each branch in the queue.

## To do

- [ ] Confirm the cause: read the event and the triggering run of `gates` of 50435070351, and the log of 50432742685.
- [ ] Choose the correction with the owner of R-252, and put the choice to the operator as a question first. Candidates from the analysis, none chosen: (a) put the concurrency group on the job, so that a run whose job is skipped takes no place in the group; (b) after the self-restart, check that a run of the workflow is pending or running, and start one again if none is. Each candidate changes `merge-to-dev.yml`, which works only from `main` (R-198, R-252 item 6).
- [ ] A test or a record that shows a next step after a cancelled self-restart.
