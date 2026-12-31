-- The runs of a bot as the lead of a workstream (WKS-012, WKS-046 to WKS-049, task WK5 of
-- docs/proposals/workstreams.md). The reference of a trigger of the kind `workstream` is the ID of the
-- workstream.
alter table bots.triggers drop constraint triggers_kind_check;
alter table bots.triggers add constraint triggers_kind_check check (
    kind in ('schedule', 'mention', 'label', 'failed_workflow_run', 'issue_opened',
             'pull_request_opened', 'manual', 'workstream')
);
