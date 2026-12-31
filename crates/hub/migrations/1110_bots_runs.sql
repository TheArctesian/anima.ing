-- One record for each run of a bot (THR-296, task TH234 of docs/proposals/agent-threads.md).
--
-- The record starts in the transaction that claims the run (`bots.bots.active_run`) and ends in the
-- statement that clears it, so a run has one end. `run` is the ID of `active_run`: the run of the
-- runner of the hub, or the launch on a node. `device_id` is the machine (null: the hub), with no
-- foreign key as `bots.device_id`. `thread` is the run on the hub, and on a node the thread that the
-- node bound; null until then, and for a start that was refused. The trigger is null when it is
-- gone: a trigger of a refused start waits again, can be refused later, and the hub deletes refused
-- triggers after their time (`bots::events::forget`), while the record of the run stays.
-- `result` and `reason` are fixed words of the hub, never a word of the runner, the node or a
-- program: no column holds text of a prompt, a reply, GitHub or an error (LOG-007, THR-280).
create table bots.runs (
    run        uuid        primary key,
    bot_id     uuid        not null references bots.bots (id) on delete cascade,
    trigger_id uuid        references bots.triggers (id) on delete set null,
    thread     uuid,
    device_id  uuid,
    started_at timestamptz not null,
    ended_at   timestamptz,
    result     text        check (result in ('succeeded', 'failed', 'stopped', 'lost', 'refused',
                                             'not_known')),
    reason     text        check (reason in (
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
                               'not_recorded', 'unknown_outcome', 'unknown_stop')),
    constraint runs_end check ((ended_at is null) = (result is null)
                               and (ended_at is null) = (reason is null)),
    constraint runs_order check (ended_at >= started_at)
);

create index runs_page on bots.runs (bot_id, started_at desc, run desc);
create index runs_trigger on bots.runs (trigger_id);
create unique index runs_one_open on bots.runs (bot_id) where ended_at is null;

-- The run that is active now gets its record, so that its end is recorded too. Its trigger is the
-- started one that names the run (on the hub, and on a node before the node bound a thread) or the
-- thread that the node bound to the launch; when none does, the record has no trigger. Its start is
-- the last claim of the bot on that machine (1105), else the time of the trigger, else now.
insert into bots.runs (run, bot_id, trigger_id, thread, device_id, started_at)
select bot.active_run, bot.id, started.id,
       case when bot.active_device_id is null then bot.active_run else launched.thread_id end,
       bot.active_device_id, coalesce(machine.last_run_at, started.at, now())
from bots.bots as bot
left join lateral (
    select launch.thread_id from agent_threads.launches as launch
    where launch.launch_id = bot.active_run and launch.device_id = bot.active_device_id
      and launch.thread_id is not null
    limit 1
) as launched on true
left join lateral (
    select candidate.id, candidate.at from bots.triggers as candidate
    where candidate.bot_id = bot.id and candidate.outcome = 'started'
      and candidate.thread in (bot.active_run, launched.thread_id)
    order by candidate.at desc, candidate.id desc limit 1
) as started on true
left join bots.machine_runs as machine
    on machine.bot_id = bot.id and machine.device_id is not distinct from bot.active_device_id
where bot.active_run is not null
on conflict do nothing;
