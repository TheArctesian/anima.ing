-- The bots domain's tables (range 1100-1119; THR-261 to THR-285, task TH189 of
-- docs/proposals/agent-threads.md; K1 approved by R-NEW-codev6f).
--
-- A bot is a standing agent of Code: a name, one program, one repository of one project, a
-- place (a node and its folder, or the hub when both are null), its instructions and its
-- triggers. The instructions are not a secret (THR-263), but no audit entry and no log holds
-- them (THR-280). The confirmation of the terms (THR-273) is cleared by each change of the
-- definition (OD-THR142 C). The project, the repository and the device are in other domains:
-- no foreign key, because a later read names a gone repository or node (TH190, BOT-022).
-- `active_run` is the thread of the active run: the runner sets it (TH193); no code of TH189
-- does. The triggers are written by the schedule and the event reader (TH190, TH191).
-- Privileges: migration 0001's default privileges give `anima_runtime` what it needs on the
-- new schema (K2 "Roles").
create schema bots;

create table bots.bots (
    id                   uuid        primary key,
    name                 text        not null unique
                             check (name ~ '^[a-z][a-z0-9-]{0,31}$'),
    program              text        not null check (program in ('claude_code', 'codex')),
    project_id           uuid        not null,
    repository_id        uuid        not null,
    device_id            uuid,
    folder               text        check (char_length(folder) between 1 and 4096),
    instructions         text        not null
                             check (char_length(instructions) between 1 and 20000),
    schedule_time        text        check (schedule_time ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
    schedule_days        text[],
    schedule_every_hours integer     check (schedule_every_hours between 1 and 168),
    schedule_time_zone   text        check (char_length(schedule_time_zone) between 1 and 64),
    events               text[]      not null default '{}'
                             check (events <@ array['mention', 'label', 'failed_workflow_run']),
    workers              integer     not null check (workers >= 0),
    paused               boolean     not null default false,
    skipped_while_paused integer     not null default 0 check (skipped_while_paused >= 0),
    active_run           uuid,
    terms_at             timestamptz,
    terms_revision       integer,
    terms_program        text        check (terms_program in ('claude_code', 'codex')),
    terms_device_id      uuid,
    terms_folder         text,
    revision             integer     not null check (revision >= 1),
    created_at           timestamptz not null,
    changed_at           timestamptz not null,
    constraint bots_place check ((device_id is null) = (folder is null)),
    constraint bots_schedule check (
        (schedule_time_zone is null
            and schedule_time is null and schedule_days is null and schedule_every_hours is null)
        or (schedule_time_zone is not null and schedule_every_hours is null
            and schedule_time is not null and cardinality(schedule_days) between 1 and 7
            and schedule_days <@ array['monday', 'tuesday', 'wednesday', 'thursday', 'friday',
                                       'saturday', 'sunday'])
        or (schedule_time_zone is not null and schedule_every_hours is not null
            and schedule_time is null and schedule_days is null)
    ),
    constraint bots_trigger check (schedule_time_zone is not null or cardinality(events) > 0),
    constraint bots_terms check (
        (terms_at is null) = (terms_revision is null)
        and (terms_at is null) = (terms_program is null)
        and (terms_device_id is null) = (terms_folder is null)
        and (terms_at is not null or terms_device_id is null)
    )
);

-- "Who may ask" (THR-268): the numeric GitHub account ID is the only thing that a gate
-- compares; `login` is the last login that the hub saw, data that is never compared (MCP-008).
create table bots.askers (
    bot_id  uuid   not null references bots.bots (id) on delete cascade,
    account bigint not null check (account between 1 and 9007199254740992),
    login   text   check (char_length(login) between 1 and 100),
    primary key (bot_id, account)
);

-- What each trigger did (THR-265 to THR-268, THR-280). `reference` is made by the hub
-- (issue#3, pull#12, run#123456 or a time), never text of GitHub. `request` makes a retry of
-- `runBot` one trigger (TH190).
create table bots.triggers (
    id            uuid        primary key,
    bot_id        uuid        not null references bots.bots (id) on delete cascade,
    kind          text        not null
                      check (kind in ('schedule', 'mention', 'label', 'failed_workflow_run', 'manual')),
    reference     text        not null check (char_length(reference) between 1 and 64),
    repository_id uuid,
    author        bigint      check (author between 1 and 9007199254740992),
    author_login  text        check (char_length(author_login) between 1 and 100),
    at            timestamptz not null,
    outcome       text        not null check (outcome in ('started', 'waiting', 'skipped', 'refused')),
    reason        text        check (reason ~ '^[a-z_]{1,40}$'),
    thread        uuid,
    request       uuid        unique,
    constraint triggers_outcome check ((outcome = 'started') = (reason is null))
);

create index triggers_page on bots.triggers (bot_id, at desc, id desc);
