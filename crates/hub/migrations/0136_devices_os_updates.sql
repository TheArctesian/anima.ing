-- The reports of the Anima OS updater of each device and its update history (K2 0136; R-905,
-- OD-AOS19; AOS-026, AOS-034, AOS-046; K8 Section 4 `osUpdate`; task OS5-A7).
--
-- `reports`: one row for each device whose daemon sent an `osUpdate` member, written in the
-- transaction of each accepted batch of that device. `report` is the member as the hub accepted
-- it (K8 Section 4: fixed codes, versions and times only, checked before it is written), and null
-- while the newest batch had none. `received_at` is the hub's time of that batch. `release` is the
-- installed release of the newest report that gave one; it stays when a batch has no report, so
-- that the next entry of the history names the release before it.
--
-- `history`: one entry each time the `last` of a report has a version or a result that differs
-- from the newest entry of the device (AOS-034): the time and the version of the result as the
-- device gave them, the result (`failed` for a code that the hub does not know), the installed
-- release before it when the hub knew one, and the hub's time of the entry. The hub keeps the
-- newest 100 entries of each device. Who asked for an update is in the audit log
-- (`requestDeviceOsUpdate`), not here.
--
-- No row holds a job name, a container name, a path, a secret or other text from the device
-- (LOG-007). The migration only adds.

create schema os_updates;

create table os_updates.reports (
    device_id uuid primary key references devices.devices (id) on delete cascade,
    report jsonb null check (report is null or jsonb_typeof(report) = 'object'),
    received_at timestamptz not null,
    release text null check (release ~ '^[0-9]{14}$')
);

create table os_updates.history (
    id uuid primary key,
    device_id uuid not null references devices.devices (id) on delete cascade,
    at timestamptz not null,
    version text not null check (version ~ '^[0-9]{14}$'),
    result text not null check (result in ('current', 'rolled_back', 'refused', 'held', 'failed')),
    previous text null check (previous ~ '^[0-9]{14}$'),
    recorded_at timestamptz not null
);

create index history_newest on os_updates.history (device_id, recorded_at desc, id desc);
