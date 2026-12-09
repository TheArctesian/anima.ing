-- TH210, R-NEW-hubsessions (K2): a start of a session on the hub keeps the same receipts as a start on
-- a node. `launches` and `remote_commands` get a placement (`node` or `hub`), and their device can be
-- NULL, with the check of `summaries` (R-778): the device is set exactly when the placement is
-- `node`. A launch on the hub is no K10 item: the run of the runner of the hub is its holder, so its
-- start needs no authorization of a dispatch. No new column holds a prompt or any content.

alter table agent_threads.launches
    alter column device_id drop not null,
    add column placement text not null default 'node' check (placement in ('node', 'hub')),
    add constraint launches_placement_device check ((placement = 'node') = (device_id is not null));

-- The holder evidence `created` of a node needs the authorization of its dispatch (K10 Section 6.5
-- B); the run of the hub has no dispatch.
do $$
declare
    name text;
begin
    select conname into strict name from pg_constraint
    where conrelid = 'agent_threads.launches'::regclass and contype = 'c'
      and pg_get_constraintdef(oid) like '%''created''%authorization%'
      and pg_get_constraintdef(oid) not like '%publication%';
    execute format('alter table agent_threads.launches drop constraint %I', name);
end;
$$;

alter table agent_threads.launches
    add constraint launches_created_authorized
        check (placement = 'hub' or evidence is distinct from 'created' or "authorization" is not null);

alter table agent_threads.remote_commands
    alter column device_id drop not null,
    add column placement text not null default 'node' check (placement in ('node', 'hub')),
    add constraint remote_commands_placement_device check ((placement = 'node') = (device_id is not null));

-- The run of a launch on the hub; a thread on the hub has the ID of its run (R-778).
create unique index launches_hub_run on agent_threads.launches (runner_id) where placement = 'hub';
