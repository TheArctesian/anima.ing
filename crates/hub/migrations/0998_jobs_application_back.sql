-- The work type `application_back`: one managed application back to the images of its kept version
-- (K2 range 0980-0999; hosted applications plan task H19, HOST-032; contract K10 Sections 6.4.9 and
-- 7). The host clause of `jobs_work_shape` is that of 0996 with `application_back` added (no secret,
-- at most 600 seconds: K10 Section 7 for `data` false; `data` true is task H61); the other clauses
-- are unchanged. An apply, a way back and a removal of one application never run at the same time,
-- so the index of the active items holds the three types.
--
-- A different branch that also replaces `jobs_work_shape` (task TH133, `0997_jobs_device_work`)
-- must keep the clause of `application_back` when it lands after this one, and this one keeps its
-- clauses when it lands first.
--
-- Privileges: unchanged.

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

drop index jobs.jobs_application_active;
create index jobs_application_active on jobs.jobs (machine_id, (parameters->>'application'))
    where work_type in ('application_apply', 'application_back', 'application_remove')
      and state in ('claimed', 'preparing', 'running', 'finishing');
