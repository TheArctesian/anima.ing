-- The events "Issue opened" and "PR opened" of bots of Code (THR-294, task TH225 of
-- docs/proposals/agent-threads.md).
--
-- A bot can now run when an issue or a pull request is opened in its repository by an account
-- of "Who may ask". The event keeps the key `opened:<id>` of migration 1101, so one issue or pull
-- request starts at most one run of a bot, also for a bot that listens to a mention too.
alter table bots.bots drop constraint bots_events_check;
alter table bots.bots add constraint bots_events_check check (
    events <@ array['mention', 'label', 'failed_workflow_run', 'issue_opened', 'pull_request_opened']
);

alter table bots.triggers drop constraint triggers_kind_check;
alter table bots.triggers add constraint triggers_kind_check check (
    kind in ('schedule', 'mention', 'label', 'failed_workflow_run', 'issue_opened',
             'pull_request_opened', 'manual')
);
