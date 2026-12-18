-- The update of the daemons of a hub (K2 0940-0959; R-900 item 3; ROL-022 to ROL-032, ROL-046,
-- ROL-048; K8 Section 8).
--
-- `machines`: one row for each device whose daemon pushed, written in the transaction of each
-- accepted batch, or by a hold or a "Try again" of the operator. `batch_at` and `installed` are the
-- time and the `daemonVersion` of the newest batch, so that the rules of a rollout read no table
-- of `metrics` (K3: `metrics` imports `rollout`). `anima_os` is true when that batch had
-- `daemonBuild.updater` `anima_os` (AOS-030). `said` is true when that batch had an `update`
-- member (K8 Section 8.1); its fields are then set, and else null (ROL-044). `held` is the hold of
-- the operator (ROL-028). `told` is the version that the hub told the machine last. `again_*` is
-- the "Try again" of the operator (ROL-032): the version, when it was pressed, when an answer first
-- carried `again`, and the `last` of the machine at the press, so that the hub stops sending
-- `again` when the machine reports a newer try.
--
-- `rollouts`: one row for each rollout, with its version, its start, its actor kind (`user` for a
-- press, `hub` for an automatic rollout, ROL-047, ROL-052), the first machine (ROL-025), a pause,
-- a stop (by the operator, or for the machine that rolled back or refused, ROL-027), a roll back
-- of each updated machine (ROL-027), the end, and the machines whose failure the operator saw and
-- continued after. One automatic rollout at most for each version (ROL-050), and one open rollout
-- at most (`rollouts_one_open`).
--
-- `steps`: the machines of each step of a rollout (ROL-023), with the start and the good time of
-- the step (ROL-026). A device is a value in the list, not a key: a deleted device leaves its step.
--
-- `releases`: the daemon releases that the hub checked in its folder (ROL-007, ROL-008), written
-- again after each check of the folder, so that the push, the routes and the API read them without
-- a read of the folder. The folder stays the copy that the routes serve; the record is checked
-- again with the public key before each answer.
--
-- `setting`: one row, the setting "Update automatically" (ROL-046, default "Machines and hub",
-- R-897), its window as a rule with fields (ROL-048, MW-004: lower-case week days, a start, a
-- number of hours, a time zone, all null for no window), and the newest read of the release host
-- (ROL-006) with its fault word.
--
-- No row holds a secret, a token, an address or a byte of a release (LOG-007). The migration only
-- adds (ROL-034).

create schema rollout;

create table rollout.machines (
    device_id uuid primary key references devices.devices (id) on delete cascade,
    batch_at timestamptz null,
    installed text null check (char_length(installed) between 1 and 64),
    anima_os boolean not null default false,
    said boolean not null default false,
    target text null check (target ~ '^[A-Za-z0-9_-]{1,64}$'),
    switch_on boolean null,
    previous text null check (char_length(previous) between 1 and 64),
    busy boolean null,
    last_version text null check (char_length(last_version) between 1 and 64),
    last_result text null check (last_result in ('installed', 'rolled_back', 'refused')),
    last_cause text null check (last_cause in (
        'record_signature', 'record_mismatch', 'file_mismatch', 'lower_version',
        'not_replaceable', 'fetch_failed', 'no_space', 'start_failed', 'no_check', 'asked',
        'failed'
    )),
    last_tries smallint null check (last_tries between 1 and 2),
    held boolean not null default false,
    told text null check (char_length(told) between 1 and 64),
    again_version text null check (char_length(again_version) between 1 and 64),
    again_asked_at timestamptz null,
    again_sent_at timestamptz null,
    again_from text null check (char_length(again_from) between 1 and 128),
    constraint machines_said_whole check (
        (said and target is not null and switch_on is not null and busy is not null)
        or (not said and target is null and switch_on is null and previous is null
            and busy is null and last_version is null)
    ),
    constraint machines_last_whole check (
        (last_version is null) = (last_result is null)
        and (last_version is null) = (last_tries is null)
        and (last_cause is null or last_result in ('rolled_back', 'refused'))
    ),
    constraint machines_again_whole check (
        (again_version is null) = (again_asked_at is null)
        and (again_sent_at is null or again_version is not null)
    )
);

create table rollout.rollouts (
    id uuid primary key,
    version text not null check (version ~ '^[0-9]{1,9}\.[0-9]{1,9}\.[0-9]{1,9}$'),
    started_at timestamptz not null,
    actor_kind text not null check (actor_kind in ('user', 'hub')),
    first_device_id uuid null,
    paused_at timestamptz null,
    stopped_at timestamptz null,
    stopped_by text null check (stopped_by in ('operator', 'machine')),
    stopped_for uuid null,
    rolled_back_at timestamptz null,
    finished_at timestamptz null,
    continued_after uuid[] not null default '{}',
    constraint rollouts_stop_whole check (
        (stopped_at is null) = (stopped_by is null)
        and (stopped_for is null or stopped_by = 'machine')
    )
);

create index rollouts_newest on rollout.rollouts (started_at desc);

create unique index rollouts_automatic_once on rollout.rollouts (version)
    where actor_kind = 'hub';

-- One open rollout for the hub at a time: running, paused, or halted for a machine (a halt works
-- as a pause until the operator continues, ROL-027). Two presses, or a press and the automatic
-- start, at the same moment cannot both open one.
create unique index rollouts_one_open on rollout.rollouts ((true))
    where rolled_back_at is null and finished_at is null
        and (stopped_at is null or stopped_for is not null);

create table rollout.steps (
    rollout_id uuid not null references rollout.rollouts (id) on delete cascade,
    position int not null check (position >= 0),
    machines uuid[] not null check (cardinality(machines) >= 1),
    started_at timestamptz null,
    good_at timestamptz null,
    primary key (rollout_id, position),
    constraint steps_good_after_start check (good_at is null or started_at is not null)
);

create table rollout.releases (
    target text not null check (target in ('linux-x86_64', 'darwin-universal')),
    version text not null check (version ~ '^[0-9]{1,9}\.[0-9]{1,9}\.[0-9]{1,9}$'),
    replaces_from text not null check (replaces_from ~ '^[0-9]{1,9}\.[0-9]{1,9}\.[0-9]{1,9}$'),
    restore_needed boolean not null,
    size bigint not null check (size > 0),
    checked_at timestamptz not null,
    primary key (target, version)
);

create table rollout.setting (
    id boolean primary key default true check (id),
    automatic text not null default 'machines_and_hub'
        check (automatic in ('off', 'machines', 'machines_and_hub')),
    window_days text[] null check (
        window_days <@ array['mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun']
        and cardinality(window_days) between 1 and 7
    ),
    window_start time null,
    window_hours smallint null check (window_hours between 1 and 24),
    window_time_zone text null check (char_length(window_time_zone) between 1 and 64),
    read_at timestamptz null,
    read_fault text null check (read_fault in (
        'address', 'unreachable', 'status', 'refused', 'disk', 'late'
    )),
    constraint setting_window_whole check (
        (window_days is null and window_start is null and window_hours is null
            and window_time_zone is null)
        or (window_days is not null and window_start is not null and window_hours is not null
            and window_time_zone is not null)
    ),
    -- Each release that a machine runs or keeps as its previous version and that the release host
    -- did not have at the newest read (R-908 item 3), as `<target>/<version>`.
    read_missing text[] not null default '{}' check (cardinality(read_missing) <= 256),
    constraint setting_fault_read check (read_fault is null or read_at is not null)
);

insert into rollout.setting default values;
