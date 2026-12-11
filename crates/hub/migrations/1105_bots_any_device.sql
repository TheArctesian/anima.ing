-- "Any device" for bots of Code (THR-291, task TH221 of docs/proposals/agent-threads.md).
--
-- A bot on any device names no node: for each run the hub picks the hub or a node. The
-- confirmation of the terms keeps the place that it confirmed, so it keeps "any device" too. The
-- node of the active run is `active_device_id` (null: the run is on the hub, or no run is active),
-- so that the hub settles and stops the run on the machine where it runs; a bot on a node that
-- has an active run now gets its node. `bots.machine_runs` keeps, for each bot and each machine
-- (a null device is the hub), when the hub last started a run of the bot there: the tie of the
-- pick goes to the oldest. No foreign key to a device: a later read names a gone node (BOT-022).
alter table bots.bots
    add column any_device boolean not null default false,
    add column terms_any_device boolean not null default false,
    add column active_device_id uuid;

update bots.bots set active_device_id = device_id
    where active_run is not null and device_id is not null;

alter table bots.bots
    add constraint bots_any_device check (not any_device or device_id is null),
    add constraint bots_terms_any_device
        check (not terms_any_device or (terms_at is not null and terms_device_id is null)),
    add constraint bots_active_device check (active_device_id is null or active_run is not null);

create table bots.machine_runs (
    bot_id      uuid        not null references bots.bots (id) on delete cascade,
    device_id   uuid,
    last_run_at timestamptz not null,
    unique nulls not distinct (bot_id, device_id)
);
