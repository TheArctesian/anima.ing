create table jobs.application_configuration_work (
    job_id uuid primary key references jobs.jobs(id) on delete cascade,
    application_id uuid not null,
    device_id uuid not null,
    generation uuid not null
);
create index application_configuration_work_device
    on jobs.application_configuration_work (device_id);

create table jobs.application_configuration (
    application_id uuid primary key references jobs.application_machines(application_id) on delete cascade,
    device_id uuid not null,
    generation uuid not null,
    work_id uuid not null,
    attempt bigint not null check (attempt > 0),
    offered boolean not null,
    revision uuid unique,
    recorded_at timestamptz,
    services jsonb,
    evidence_until timestamptz,
    confirmed_signer text check (length(confirmed_signer) = 43),
    check ((revision is null and recorded_at is null and services is null and confirmed_signer is null and evidence_until is null)
        or (revision is not null and recorded_at is not null and services is not null and confirmed_signer is not null
            and evidence_until is not null and evidence_until > recorded_at)),
    check (case when jsonb_typeof(services) = 'array' then jsonb_array_length(services) between 1 and 32
                else services is null end)
);
create index application_configuration_device
    on jobs.application_configuration (device_id);

create table jobs.application_configuration_grants (
    credential_id uuid not null references access.api_tokens(id) on delete cascade,
    operator_id uuid not null references access.operators(id) on delete cascade,
    application_id uuid not null,
    device_id uuid not null references devices.devices(id) on delete cascade,
    generation uuid not null,
    expires_at timestamptz not null,
    primary key (credential_id, application_id, device_id)
);
create index application_configuration_grants_device
    on jobs.application_configuration_grants (device_id);
