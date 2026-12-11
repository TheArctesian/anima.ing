-- The work type `adopted_apply` and the list of adopted projects that a machine reports (K2 range
-- 0980-0999; hosted applications plan task H16; contract K10 Sections 6.4.7 and 7, version 0.9;
-- R-NEW-h16adopt). The host clause of `jobs_work_shape` is that of 0998 (task H19, which adds
-- `application_back`; its clause is copied here word for word, and it is harmless before 0998
-- lands) with `adopted_apply` added (no secret, at most 1800 seconds); the other clauses are
-- unchanged. The list is only for the
-- screen: the hub never decides from it whether it queues an item.
--
-- This file is the last number of the K2 range of the jobs (0980-0999); the range is full. The
-- branch of task TH133 (`0997_jobs_device_work`) also replaces `jobs_work_shape`: it needs a new
-- K2 range, and a migration after this one that keeps each clause of this file.
--
-- Privileges: unchanged; the new table is in the schema of the jobs.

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

-- One project of one machine has at most one `adopted_apply` that is not final.
create index jobs_adopted_active on jobs.jobs (machine_id, (parameters->>'project'))
    where work_type = 'adopted_apply'
      and state in ('claimed', 'preparing', 'running', 'finishing');

create table jobs.adopted_lists (
    device_id   uuid        primary key references devices.devices (id) on delete cascade,
    complete    boolean     not null,
    projects    jsonb       not null check (jsonb_typeof(projects) = 'array'),
    reported_at timestamptz not null
);
