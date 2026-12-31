-- The end of a run whose account the vendor refused (THR-345; task TH256 of
-- docs/proposals/agent-threads.md).
alter table bots.runs
    drop constraint runs_reason_check,
    add constraint runs_reason_check check (reason in (
                               'completed',
                               'step_failed', 'isolation_failed', 'secret_failed',
                               'workspace_failed', 'program_mismatch', 'timed_out', 'limit_disk',
                               'buffer_full', 'sign_in_removed', 'sign_in_refused', 'turn_failed',
                               'start_failed', 'other_failure',
                               'bot_stopped', 'operator', 'thread_ended', 'stopped_without_runner',
                               'not_followed', 'runner_lost', 'orphan', 'update', 'launch_unknown',
                               'node_unavailable',
                               'slots_full', 'egress_open', 'too_small', 'runner_refused',
                               'node_refused', 'not_started',
                               'interrupted', 'not_shared', 'no_turn', 'turn_not_ended',
                               'not_recorded', 'unknown_outcome', 'unknown_stop',
                               'program_failed', 'program_killed'));
