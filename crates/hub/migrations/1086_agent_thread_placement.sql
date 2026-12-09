-- TH193, R-NEW-botruns (K2): a thread runs on a node or on the hub. A thread on the hub (a run of a
-- bot on the runner of the hub, K12) has no device; its runner ID is the ID of its run, unique among
-- the threads on the hub.
alter table agent_threads.summaries
    alter column device_id drop not null,
    add column placement text not null default 'node' check (placement in ('node', 'hub')),
    add constraint summaries_placement_device check ((placement = 'node') = (device_id is not null));

create unique index summaries_hub_runner_idx on agent_threads.summaries (runner_id) where placement = 'hub';
