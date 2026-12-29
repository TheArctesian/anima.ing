-- The workstreams domain's tables (range 1220-1239; WKS-001 to WKS-010, WKS-022 to WKS-024 and
-- WKS-032 of docs/proposals/workstreams.md, task WK3).
--
-- A workstream is one purpose that stays over many threads. The names, the brief, the pieces and
-- the decisions are text of the person: no audit entry and no log holds them (LOG-007). The state
-- of a piece is never a column: the hub works it out from facts at each read (WKS-006). The hub
-- keeps the last fact of a pull request that it read, for a time when GitHub cannot be read, and
-- the commit of a merge that it saw. The projects, the repositories and the threads are in other
-- domains and have no foreign key: a workstream outlives them, and its deletion never touches a
-- thread. Privileges: migration 0001's default privileges give `anima_runtime` what it needs.
create schema workstreams;

create table workstreams.workstreams (
    id                uuid        primary key,
    revision          integer     not null check (revision >= 1),
    name              text        not null check (char_length(name) between 1 and 80),
    state             text        not null check (state in ('active', 'paused', 'finished')),
    level             text        not null check (level in ('propose', 'work', 'full_auto')),
    purpose           text        not null check (char_length(purpose) <= 8000),
    not_part_of_it    text        not null check (char_length(not_part_of_it) <= 8000),
    finished_when     text        not null check (char_length(finished_when) <= 8000),
    open_questions    text        not null check (char_length(open_questions) <= 8000),
    lead_bot_id       uuid        references bots.bots (id) on delete set null,
    at_once           integer     not null check (at_once >= 1),
    review            boolean     not null,
    merges_own_checks boolean     not null,
    reads_everyone    boolean     not null,
    created_at        timestamptz not null,
    changed_at        timestamptz not null
);

create table workstreams.projects (
    workstream_id uuid     not null references workstreams.workstreams (id) on delete cascade,
    project_id    uuid     not null,
    position      smallint not null check (position between 1 and 20),
    primary key (workstream_id, project_id)
);

-- The branches that the hub may merge into (WKS-034). No code merges yet (WK10).
create table workstreams.merges (
    workstream_id uuid    not null references workstreams.workstreams (id) on delete cascade,
    repository_id uuid    not null,
    branch        text    not null check (octet_length(branch) between 1 and 255),
    method        text    not null check (method in ('merge', 'squash', 'rebase')),
    own_procedure boolean not null,
    position      integer not null check (position >= 1),
    primary key (workstream_id, repository_id, branch)
);

-- `standing` is the word of the person. `request` makes a repeat of addWorkstreamPiece the same
-- piece. `pull_request_state` is the last fact that the hub read on GitHub, at
-- `pull_request_seen_at`; `pull_request_revision` counts the links and the reads, so a read that
-- started before a different write is not stored. `merge_finishes` says that the merge went into a
-- branch of `merges`, or into the default branch when `merges` had none for the repository. A later
-- change of `merges` can set it and never takes it back: finished work stays finished.
create table workstreams.pieces (
    id                  uuid        primary key,
    workstream_id       uuid        not null
                            references workstreams.workstreams (id) on delete cascade,
    request             uuid        unique,
    position            integer     not null check (position >= 1),
    title               text        not null check (char_length(title) between 1 and 120),
    description         text        not null check (char_length(description) <= 8000),
    finish_line         text        not null check (char_length(finish_line) <= 2000),
    serves              text        check (char_length(serves) between 1 and 2000),
    by_lead             boolean     not null default false,
    standing            text        not null
                            check (standing in ('proposed', 'accepted', 'dropped', 'done')),
    repository_id       uuid,
    issue_number        integer     check (issue_number >= 1),
    pull_request_number integer     check (pull_request_number >= 1),
    pull_request_state  text
                            check (pull_request_state in ('open', 'ready', 'closed', 'merged')),
    pull_request_revision integer   not null default 0,
    pull_request_seen_at timestamptz,
    merged_base         text,
    merged_into_default boolean     not null default false,
    merged_sha          text        check (merged_sha ~ '^[0-9a-f]{40}$'),
    merge_finishes      boolean     not null default false,
    decision_changed    boolean     not null default false,
    brief_changed       boolean     not null default false,
    created_at          timestamptz not null,
    changed_at          timestamptz not null,
    constraint pieces_forge check (
        repository_id is not null or (issue_number is null and pull_request_number is null)
    ),
    constraint pieces_seen check (pull_request_state is null or pull_request_number is not null),
    constraint pieces_merged check (
        (merged_base is null) = (pull_request_state is distinct from 'merged')
    ),
    constraint pieces_merge_facts check (
        merged_base is not null
        or (merged_sha is null and not merged_into_default and not merge_finishes)
    ),
    -- One pull request is the work of one piece.
    constraint pieces_one_pull_request unique (repository_id, pull_request_number)
);

create index pieces_order on workstreams.pieces (workstream_id, position);

create table workstreams.piece_waits (
    piece_id  uuid not null references workstreams.pieces (id) on delete cascade,
    waits_for uuid not null references workstreams.pieces (id) on delete cascade,
    primary key (piece_id, waits_for),
    constraint waits_for_another check (piece_id <> waits_for)
);

create table workstreams.piece_threads (
    piece_id  uuid        not null references workstreams.pieces (id) on delete cascade,
    thread_id uuid        not null,
    linked_at timestamptz not null,
    primary key (piece_id, thread_id)
);

-- A question to the person, and the decision once it has an answer (WKS-022, WKS-023).
create table workstreams.decisions (
    id             uuid        primary key,
    workstream_id  uuid        not null
                       references workstreams.workstreams (id) on delete cascade,
    revision       integer     not null check (revision >= 1),
    question       text        not null check (char_length(question) between 1 and 2000),
    options        text[]      not null check (cardinality(options) between 2 and 4),
    recommendation text        check (char_length(recommendation) <= 2000),
    answer         text        check (char_length(answer) between 1 and 2000),
    reason         text        check (char_length(reason) <= 2000),
    by_lead        boolean     not null default false,
    asked_at       timestamptz not null,
    decided_at     timestamptz,
    constraint decisions_answer check ((answer is null) = (decided_at is null))
);

create index decisions_of on workstreams.decisions (workstream_id);

create table workstreams.decision_pieces (
    decision_id uuid not null references workstreams.decisions (id) on delete cascade,
    piece_id    uuid not null references workstreams.pieces (id) on delete cascade,
    primary key (decision_id, piece_id)
);
