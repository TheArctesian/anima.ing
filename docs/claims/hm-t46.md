---
task: HM-T46
plan: docs/proposals/hosted-mode.md
machine: Stephens-MacBook-Pro.local
agent: Claude Code
branch: hosted/hm-t46-relay-move
started: 2026-12-03
---

A move to a different relay in link/ (HMD-079 to HMD-081).

Its branch is built and local: it waits for the ruling on HM-T43, because a contract text and its ruling merge before the code that depends on it (PLN-011). Do not land it before. A copy of the branch was pushed before this hold; its gates run is cancelled, so the merge train does not take it. Do not run its gates again.
