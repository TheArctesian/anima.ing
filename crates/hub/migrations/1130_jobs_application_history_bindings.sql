-- Give existing bindings a private identity but no trustworthy installed history.
alter table jobs.application_machines
    add column history_generation uuid not null default gen_random_uuid(),
    add column history_known boolean not null default false,
    add column history_installed boolean not null default false,
    add column history_legacy boolean not null default true,
    add column history_ordinal bigint not null default 0 check (history_ordinal >= 0),
    add constraint application_history_install_known check (not history_installed or history_known);

alter table jobs.application_machines alter column history_legacy set default false;

-- Existing orphan rows remain inaccessible. Deletion of a live device retires its bindings.
alter table jobs.application_machines
    add constraint application_history_live_device
        foreign key (device_id) references devices.devices(id) on delete cascade not valid;

create table jobs.application_history_work (
    job_id uuid primary key references jobs.jobs(id) on delete cascade,
    application_id uuid not null,
    device_id uuid not null,
    generation uuid not null,
    ordinal bigint not null check (ordinal > 0),
    kind text check (kind in ('install', 'update', 'remove')),
    unique (application_id, device_id, generation, ordinal)
);

create table jobs.application_history_grants (
    id uuid primary key default gen_random_uuid(),
    credential_id uuid not null references access.api_tokens(id) on delete cascade,
    operator_id uuid not null references access.operators(id) on delete cascade,
    application_id uuid not null,
    device_id uuid not null references devices.devices(id) on delete cascade,
    generation uuid not null,
    expires_at timestamptz not null,
    unique (credential_id, application_id, device_id)
);
