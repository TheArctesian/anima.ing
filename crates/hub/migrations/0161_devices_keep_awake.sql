-- The setting "Keep awake" of a device and what its daemon does about it (K8 Section 15).
--
-- `mode` is null until a person chooses one; the hub then uses the default, for which it keeps
-- whether the device hosted applications at its last batch. `state` is null when the last batch
-- did not carry one. The migration only adds.

create table devices.keep_awake (
    device_id uuid primary key references devices.devices (id) on delete cascade,
    mode text check (mode in ('never', 'on_mains', 'always')),
    state text check (state in (
        'held', 'held_idle', 'off', 'on_battery', 'power_unknown', 'unavailable', 'unsupported'
    )),
    hosts_applications boolean not null default false
);
