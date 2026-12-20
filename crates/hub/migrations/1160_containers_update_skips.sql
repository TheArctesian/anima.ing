-- The skip of one update (K2 1160; R-658, OD-HOST-65; HOST-056, task H319). The schema of the
-- domain `work/containers`, in the range 1160-1179, the next free range after `fleet/os_updates`.
--
-- `update_skips`: one skipped update for each device, kind and subject. `image_digest`: the
-- subject is an image in the form that the hub reads at its registry (HOST-021), and `skipped`
-- is the digest that the operator skipped; the read of the newer images removes the row when
-- the registry gives a different digest. `entry_version`: the subject is the identifier of a
-- catalogue entry, `skipped` its version and `revision` the revision of its recipe at the skip;
-- the read of the skips removes the row when the catalogue pins a different recipe. Who skipped
-- is in the audit log (`skipUpdate`), not here.
--
-- No row holds a container name, a log line or other text of the device that a registry would
-- not accept (LOG-007). Privileges: migration 0001's default privileges give `anima_runtime`
-- what it needs on the new schema (K2 "Roles"). The migration only adds.

create schema containers;

create table containers.update_skips (
    device_id uuid not null references devices.devices (id) on delete cascade,
    kind text not null check (kind in ('image_digest', 'entry_version')),
    subject text not null check (octet_length(subject) between 1 and 512),
    skipped text not null check (octet_length(skipped) between 1 and 128),
    revision text null check (revision ~ '^[0-9a-f]{64}$'),
    skipped_at timestamptz not null,
    primary key (device_id, kind, subject),
    check ((kind = 'entry_version') = (revision is not null)),
    check (kind <> 'image_digest' or skipped ~ '^sha256:[0-9a-f]{64}$')
);
