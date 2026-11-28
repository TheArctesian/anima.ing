-- Screen sharing on Linux (K1 `ScreenSharingSetup`, K8 Section 11; LVS-001, LVS-005, LVS-006,
-- R-NEW-lvs). One row per device: the last setup that the operator asked for. A new request
-- replaces the row, so a report that names an older request is stale (409 STALE).
--
-- `message` is one sentence for the operator and never holds the password (LOG-007).
-- Privileges: migration 0001's default privileges give `anima_runtime` its table privileges.
create table devices.screen_sharing_setups (
    device_id uuid primary key,
    request_id uuid not null,
    state text not null,
    requested_at timestamptz not null,
    finished_at timestamptz null,
    message text null,
    constraint screen_sharing_setups_device_id_fkey foreign key (device_id)
        references devices.devices (id) on delete cascade,
    constraint screen_sharing_setups_request_id_key unique (request_id),
    constraint screen_sharing_setups_state_check
        check (state in ('pending', 'set', 'no_server', 'failed')),
    -- A request is finished exactly when it is no longer pending.
    constraint screen_sharing_setups_finished_check
        check ((state = 'pending') = (finished_at is null))
);
