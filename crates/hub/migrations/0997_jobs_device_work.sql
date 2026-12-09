-- TH133, K10. A device item uses the existing queue with no job isolation. The host clause of
-- `jobs_work_shape` is that of 0996 (with `docker_prune`); the device clause is new.
-- The durable binding authorizes its account and one effect per lease generation.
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
                or (work_type = 'application_remove' and cardinality(secrets) = 0
                    and limit_seconds <= 600)
                or (work_type = 'docker_prune' and cardinality(secrets) = 0
                    and limit_seconds <= 600)
            ))
        or (kind = 'host' and work_type in ('device_prepare', 'device_reclaim')
            and forge is null and owner is null and name is null and project_id is null
            and host_api_key is null and actor is null and cardinality(secrets) = 0
            and attempt <= 1 and limit_seconds <= 600
            and (machine_id is not null or work_type = 'device_prepare'))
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

create table jobs.device_work (
    job_id uuid primary key references jobs.jobs (id) on delete cascade,
    account_id uuid not null references access.operators (id) on delete restrict,
    lease_id uuid not null,
    generation integer not null check (generation > 0),
    work_type text not null check (work_type in ('device_prepare', 'device_reclaim')),
    report jsonb check (jsonb_typeof(report) = 'object'),
    unique (account_id, lease_id, generation, work_type)
);

create index jobs_device_work_account on jobs.device_work (account_id, job_id);
