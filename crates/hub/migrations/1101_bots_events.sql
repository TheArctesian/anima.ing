-- The events of GitHub that start bots of Code (range 1100-1119; THR-267 to THR-269, task TH191
-- of docs/proposals/agent-threads.md; OD-THR129, OD-THR130).
--
-- The hub reads the comments, the opened issues and pull requests, the added labels and the
-- failed workflow runs of the repository of each bot with an event, each 60 seconds, through the
-- GitHub App of the hub. No text of GitHub is stored here: only the numeric ID of each event.

-- Where the last read of one list of one repository ended: the `since` of the next read of the
-- comments and of the issues. A read starts a little before it, and `bots.events` drops what it
-- already used.
create table bots.event_cursors (
    repository_id uuid        not null,
    list          text        not null check (list in ('comments', 'opened')),
    since         timestamptz not null,
    primary key (repository_id, list)
);

-- Each event of GitHub that a bot used, one time only (THR-267, as WHK-005): the key is made by
-- the hub from GitHub's numeric ID (comment:<id>, opened:<id>, label:<id>, run:<id>:<attempt>),
-- never from its text. `pending` is true while the event waits for a run (THR-265): at most 20
-- for each bot. `trigger_id` is the trigger that the Home shows for it, when one was written.
create table bots.events (
    bot_id     uuid        not null references bots.bots (id) on delete cascade,
    key        text        not null
                   check (key ~ '^(comment|opened|label|run):[0-9]{1,20}(:[0-9]{1,10})?$'),
    pending    boolean     not null,
    trigger_id uuid        references bots.triggers (id) on delete set null,
    at         timestamptz not null,
    primary key (bot_id, key)
);

create index events_pending on bots.events (bot_id) where pending;
