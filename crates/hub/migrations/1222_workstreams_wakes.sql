-- What wakes the lead of a workstream (range 1220-1239; WKS-012, WKS-044 to WKS-050, task WK5).
--
-- `known` holds the facts that the lead knows: fixed words and IDs, never a text. `facts` holds the ones
-- that the prompt of a run tells; they are known when its launch is queued. A binding stays when its
-- workstream is deleted, so a launch that no computer has claimed is known as one of a lead and never
-- starts. `messages` is text of the person: no audit entry and no log holds it (LOG-007).
-- Privileges: as migration 1220.
alter table workstreams.workstreams add column known text[] not null default '{}';

alter table workstreams.lead_runs
    alter column workstream_id drop not null,
    drop constraint lead_runs_workstream_id_fkey,
    add constraint lead_runs_workstream_id_fkey foreign key (workstream_id)
        references workstreams.workstreams (id) on delete set null,
    add column facts text[] not null default '{}';

create index lead_runs_of on workstreams.lead_runs (workstream_id, started_at);

create table workstreams.messages (
    id            uuid        primary key,
    workstream_id uuid        not null
                      references workstreams.workstreams (id) on delete cascade,
    text          text        not null check (char_length(text) between 1 and 2000),
    written_at    timestamptz not null,
    given_at      timestamptz
);

create index messages_waiting on workstreams.messages (workstream_id, written_at)
    where given_at is null;

-- `failed`: GitHub ended the checks of an open pull request, and one of them failed.
alter table workstreams.pieces drop constraint pieces_pull_request_state_check;
alter table workstreams.pieces add constraint pieces_pull_request_state_check
    check (pull_request_state in ('open', 'ready', 'failed', 'closed', 'merged'));

-- An agent that the lead started for a piece (WKS-051 to WKS-053). `ended` is null while its launch waits
-- for the computer. The row stays when its piece is deleted, so a launch that no computer has claimed
-- never starts. The key of the call holds the launch, so a repeat starts nothing again.
create table workstreams.piece_starts (
    launch     uuid        primary key,
    piece_id   uuid        references workstreams.pieces (id) on delete set null,
    started_at timestamptz not null,
    ended      text        check (ended in ('thread', 'failed'))
);

create index piece_starts_of on workstreams.piece_starts (piece_id);

alter table workstreams.lead_calls
    add column launch uuid references workstreams.piece_starts (launch) on delete cascade,
    drop constraint lead_calls_one_thing,
    add constraint lead_calls_one_thing check (num_nonnulls(piece_id, decision_id, launch) = 1);
