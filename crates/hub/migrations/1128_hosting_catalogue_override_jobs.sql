-- H75 extends K10 host work without changing legacy apply or existing job kinds.
alter table jobs.jobs
    drop constraint jobs_work_shape,
    add constraint jobs_work_shape check (
        (work_type in ('build', 'runner') and kind in ('container', 'native')
            and forge is not null and owner is not null and name is not null
            and host_api_key is null and actor is null)
        or (kind = 'host' and forge is null and owner is null and name is null
            and machine_id is not null and project_id is null and attempt <= 1
            and actor is null and (
                (work_type = 'container_action' and cardinality(secrets) = 0 and limit_seconds <= 120)
                or (work_type = 'application_apply' and
                    secrets in (array['compose_file'], array['compose_file', 'environment_file'])
                    and limit_seconds <= 1800)
                or (work_type in ('application_remove', 'application_back', 'docker_prune')
                    and cardinality(secrets) = 0 and limit_seconds <= 600)
                or (work_type = 'application_admission' and cardinality(secrets) = 0
                    and limit_seconds = 8 and host_api_key is null)
                or (work_type = 'catalogue_override_apply'
                    and secrets in (array['compose_file'], array['compose_file', 'environment_file'])
                    and limit_seconds <= 1800 and host_api_key is null)
                or (work_type = 'adopted_apply' and cardinality(secrets) = 0
                    and limit_seconds <= 1800)
            ))
        or (kind = 'model' and work_type in (
                'model_report', 'runtime_install', 'model_pull', 'copy_delete', 'copy_adopt',
                'server_start', 'server_stop', 'model_load', 'model_unload', 'model_measure',
                'model_keep', 'model_drain')
            and actor is not null and actor in ('User', 'Agent', 'Hub')
            and project_id is null and forge is null and owner is null and name is null
            and host_api_key is null
            and (machine_id is not null or work_type in ('model_report', 'runtime_install'))
            and secrets = case
                when work_type = 'model_pull' and parameters->'gated' = 'true'::jsonb
                then array['hf_token']::text[] else array[]::text[]
            end)
    );

-- Only the exact browser operation can link these jobs to its immutable request.
create table hosting.catalogue_override_checks (
    request_id uuid not null references hosting.catalogue_override_requests(id) on delete cascade,
    job_id uuid primary key,
    device_id uuid not null,
    enqueued_at timestamptz not null,
    enqueued_until timestamptz not null check (enqueued_until > enqueued_at),
    sequence smallint not null check (sequence between 1 and 3),
    unique (request_id, sequence),
    admission_id uuid,
    attempt integer,
    accepted_at timestamptz,
    valid_until timestamptz,
    consumed_at timestamptz,
    check (
        (admission_id is null and attempt is null and accepted_at is null and valid_until is null
            and consumed_at is null)
        or (admission_id is not null and attempt = 1 and accepted_at is not null and valid_until > accepted_at
            and (consumed_at is null or (consumed_at >= accepted_at and consumed_at < valid_until)))
    )
);

create index hosting_catalogue_override_checks_by_device
    on hosting.catalogue_override_checks (device_id, enqueued_at desc);
create index hosting_catalogue_override_checks_by_date
    on hosting.catalogue_override_checks (enqueued_at desc);

-- The first committed final acknowledgement is replayable only by its device and exact body.
create table hosting.catalogue_override_reports (
    job_id uuid primary key references jobs.jobs(id) on delete cascade,
    device_id uuid not null,
    attempt integer not null check (attempt = 1),
    body_digest bytea not null check (octet_length(body_digest) = 32),
    acknowledged_at timestamptz not null
);
