-- The newest "Check this machine" of each Anima OS device (K2 1180; OD-AOS23;
-- AOS-048; K8 Section 4 `machineCheck`; task OS3-R30).
--
-- `reports`: one row for each device whose newest batch had a `machineCheck` member, written in
-- the transaction of the batch and deleted by a batch with none and by a new or revoked daemon
-- token. `checks` is the list as the hub accepted it: the identifier and the state of each check,
-- each a word of a fixed list. `checked_at` is the time of the checks by the clock of the device;
-- `received_at` is when this report first came, by the clock of the hub.
--
-- No row holds a reason, a name, an address, a path, a secret or other text from the device
-- (LOG-007). The migration only adds.

create schema machine_checks;

create table machine_checks.reports (
    device_id uuid primary key references devices.devices (id) on delete cascade,
    checks jsonb not null check (jsonb_typeof(checks) = 'array'),
    checked_at timestamptz not null,
    received_at timestamptz not null
);
