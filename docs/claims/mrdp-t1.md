---
task: MRDP-T1
plan: docs/plans/bundled-macos-rdp-plan.md
machine: Stephen’s MacBook Pro (2)
agent: Codex
branch: macos/bundled-rdp-host
started: 2026-11-23
---

Review note (2026-12-07, Claude, approved by the operator): branch `fix/codex-review-mrdp-t1` follows
`macos/bundled-rdp-host`. It adds a test for the route-close watcher and tests for `anima-rdp-host`, the MRDP-005
active-session indicator, a handshake limit against a silent client, and the HMD-049 test for 3389 on macOS.
Merge it into your branch, or let it land after yours.
