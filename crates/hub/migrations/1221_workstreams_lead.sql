-- The tools of the lead of a workstream (range 1220-1239; WKS-014, WKS-015, task WK4,
-- R-NEW-wklead).
--
-- `summary` and `drop_proposed` are text of the lead: no audit entry and no log holds them
-- (LOG-007). `lead_runs` binds a run of a bot (`bots.runs`) to the one workstream that it leads, so
-- no call of the run names a workstream. It has no foreign key to the run, which is of a different
-- domain. `lead_calls` holds the key that the run gave to a call that made a piece or a question:
-- a repeat gives the same thing. Privileges: as migration 1220.
alter table workstreams.workstreams
    add column summary    text check (char_length(summary) between 1 and 8000),
    add column summary_at timestamptz,
    add constraint workstreams_summary check ((summary is null) = (summary_at is null));

alter table workstreams.pieces
    add column drop_proposed text check (char_length(drop_proposed) between 1 and 2000);

create table workstreams.lead_runs (
    run           uuid        primary key,
    workstream_id uuid        not null
                      references workstreams.workstreams (id) on delete cascade,
    started_at    timestamptz not null
);

create table workstreams.lead_calls (
    run         uuid not null references workstreams.lead_runs (run) on delete cascade,
    key         text not null check (char_length(key) between 1 and 64),
    piece_id    uuid references workstreams.pieces (id) on delete cascade,
    decision_id uuid references workstreams.decisions (id) on delete cascade,
    primary key (run, key),
    constraint lead_calls_one_thing check (num_nonnulls(piece_id, decision_id) = 1)
);
