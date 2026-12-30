-- A bot that stops itself and the times that it missed (THR-297, THR-298, THR-338; task TH235 of
-- docs/proposals/agent-threads.md).
--
-- `pause_cause` says why the hub paused the bot; null for a pause of the person. It has a meaning
-- only while `paused` is true: an older release of the hub resumes a bot and does not know the
-- column, so no check ties the two. `pause_reason` is the fixed word of the last run that failed or was
-- lost (`bots.runs.reason`). `failures_from` is the time of the last resume: a run that ended
-- before it does not count for THR-297.
alter table bots.bots
    add column pause_cause text check (pause_cause in ('failures', 'computer_off')),
    add column pause_reason text check (pause_reason ~ '^[a-z_]{1,40}$'),
    add column failures_from timestamptz;

-- `missed`: a time of the schedule that got no trigger within 15 minutes and starts no run
-- (THR-298). `late_on` is the day of a time that the hub handled later than that, in the time zone of
-- the bot, for the one notification of the day. `machine_down` says that the node of the bot was down
-- when the hub refused the trigger after 24 hours (THR-338).
alter table bots.triggers
    drop constraint triggers_outcome_check,
    add constraint triggers_outcome_check
        check (outcome in ('started', 'waiting', 'skipped', 'refused', 'missed')),
    add column late_on date,
    add column machine_down boolean not null default false;

create index triggers_late on bots.triggers (late_on) where late_on is not null;

-- The days whose missed times were told (THR-298): one notification for each day.
create table bots.missed_days (
    day     date        primary key,
    told_at timestamptz not null
);

-- The two ends that the computer names (THR-296): the program ended with an error, or something
-- ended it, and nobody asked for the end.
alter table bots.runs
    drop constraint runs_reason_check,
    add constraint runs_reason_check check (reason in (
                               'completed',
                               'step_failed', 'isolation_failed', 'secret_failed',
                               'workspace_failed', 'program_mismatch', 'timed_out', 'limit_disk',
                               'buffer_full', 'sign_in_removed', 'turn_failed', 'start_failed',
                               'other_failure',
                               'bot_stopped', 'operator', 'thread_ended', 'stopped_without_runner',
                               'not_followed', 'runner_lost', 'orphan', 'update', 'launch_unknown',
                               'node_unavailable',
                               'slots_full', 'egress_open', 'too_small', 'runner_refused',
                               'node_refused', 'not_started',
                               'interrupted', 'not_shared', 'no_turn', 'turn_not_ended',
                               'not_recorded', 'unknown_outcome', 'unknown_stop',
                               'program_failed', 'program_killed'));
