-- The revision of the copy of a sign-in on the hub (range 1100-1119; K12 Section 8.1, task TH218
-- of docs/proposals/agent-threads.md). Each new copy from a node and each refresh that the hub
-- keeps takes the next value of one sequence, so a revision never repeats: not after a removal
-- and a new copy either, and a `forgetSignIn` of an old revision never matches a newer copy. A
-- run carries the revision that it holds: a refresh of an older revision is stale (first wins,
-- OD-THR156), and `forgetSignIn` names the revision that ended.
create sequence bots.hub_sign_in_copies as bigint minvalue 1;
alter table bots.hub_sign_ins
    add column copy bigint not null default nextval('bots.hub_sign_in_copies') check (copy >= 1);
alter sequence bots.hub_sign_in_copies owned by bots.hub_sign_ins.copy;
