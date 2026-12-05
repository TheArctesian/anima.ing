---
task: H21 (Add a route) and H40 (streams in the client)
plan: docs/plans/hosted-applications-plan.md
machine: pop-os
agent: Claude Code (Opus 5.5)
branch: hosted/routes-add-client
started: 2026-12-05
---

The add step of the client screen Hosting → Routes (`/hosting/routes`), now that task H6 keeps the record of
the applications with their ports: an application and its port, a name, the kind (`web`, `redirect`,
`tcp_stream`, `udp_stream`) and the access, with the K1 fields that exist. Streams in the list and on the page of
a route. No K1 change.
