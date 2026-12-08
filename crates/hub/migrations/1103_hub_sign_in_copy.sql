-- The revision of the copy of a sign-in on the hub (range 1100-1119; K12 Section 8.1, task TH218
-- of docs/proposals/agent-threads.md). A new copy from a node and a refresh that the hub keeps set
-- it to the old value + 1; a row that a removal deleted starts again at 1. A run carries the
-- revision that it started with: a refresh of an older revision is stale (first wins,
-- OD-THR156), and `forgetSignIn` names the revision that ended.
alter table bots.hub_sign_ins
    add column copy bigint not null default 1 check (copy >= 1);
