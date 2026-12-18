-- H178 disposable model: a candidate delivery-time check for a sealed Compose handoff.
-- This is not a migration and no Hub build reads it. sqlx applies it to one throwaway
-- test database. Triggers attach the candidate check to the real queue transaction and
-- to the real one-use file release of the H86 operator path. Delete this file and
-- crates/hub/tests/it/projects/forge/code/compose_source/delivery* when the reviewed
-- handoff executor and its release check land with their own tests
-- (T2 and T3 of docs/research/hosting/h178-delivery-revalidation.md).
create schema h178;

-- The Hub's sampled time. The test keeps it equal to the Hub clock. The real check
-- takes the time as a parameter, as the H75 placement check does.
create table h178.clock (now timestamptz not null);
insert into h178.clock values ('2030-05-05 12:00:00+00');

-- What the confirmed receipt pinned. It stands in for an H65 receipt with the H85 and
-- H86 pins. The H65 tests prove the browser confirmation; this model does not repeat it.
create table h178.receipts (
    application_id uuid primary key,
    operator_id uuid not null,
    requester_id uuid not null,
    device_id uuid not null,
    device_revision timestamptz not null,
    enrollment uuid not null,
    repository_id uuid,
    branch text,
    commit_sha text,
    path text,
    file_sha256 text not null,
    environment_sha256 text,
    sealed_at timestamptz not null,
    expires_at timestamptz not null,
    check (expires_at > sealed_at and expires_at <= sealed_at + interval '5 minutes')
);

create function h178.reasons() returns text[] language sql immutable as $$
    select array['expired', 'owner_changed', 'requester_withdrawn', 'service_changed',
                 'machine_changed', 'source_unproven', 'source_moved', 'source_substituted',
                 'environment_changed']
$$;

-- The first failed pin of a handoff job, or null. A job with no receipt is ordinary
-- operator work and keeps the existing K10 rules.
create function h178.refusal(job uuid, at timestamptz) returns text language sql stable as $$
    select case
        when r.application_id is null then null
        when r.expires_at <= at then 'expired'
        when o.id is null then 'owner_changed'
        when t.id is null then 'requester_withdrawn'
        when b.application_id is null then 'service_changed'
        when m.device_id is null then 'machine_changed'
        when r.repository_id is not null and s.job_id is null then 'source_unproven'
        when r.repository_id is not null and s.commit_sha <> r.commit_sha then 'source_moved'
        when (r.repository_id is not null
              and (s.repository_id <> r.repository_id or s.path <> r.path))
             or j.parameters->>'fileSha256' <> r.file_sha256 then 'source_substituted'
        when j.parameters->>'environmentSha256' is distinct from r.environment_sha256
            then 'environment_changed'
    end
    from jobs.jobs j
    left join h178.receipts r on r.application_id = (j.parameters->>'application')::uuid
    left join access.operators o on o.id = r.operator_id
    left join access.api_tokens t on t.id = r.requester_id and t.operator_id = r.operator_id
        and t.scope = 'write' and t.expires_at > at
        and (t.idle_seconds is null or t.last_used_at + t.idle_seconds * interval '1 second' > at)
        and ((t.kind = 'api_key' and 'HOSTING_REQUEST' = any(t.permissions))
             or t.kind in ('login', 'command_line'))
    left join jobs.application_history_work w on w.job_id = j.id
        and w.application_id = r.application_id and w.device_id = r.device_id
        and j.machine_id = r.device_id
    left join jobs.application_machines b on b.application_id = w.application_id
        and b.device_id = w.device_id and b.history_generation = w.generation
    left join metrics.daemons m on m.device_id = r.device_id
        and m.threshold_enrollment_generation = r.enrollment
        and exists (select 1 from devices.devices d
                    where d.id = r.device_id and d.updated_at = r.device_revision)
    left join jobs.application_repository_work s on s.job_id = j.id and s.device_id = r.device_id
    where j.id = job
$$;

-- A sequence ignores rollback. A refused transaction rolls back, so this index of
-- h178.reasons() is the only record of the reason that it leaves for the test.
create sequence h178.last_refusal minvalue 1 maxvalue 100;

create function h178.refused(job uuid) returns boolean language plpgsql as $$
declare
    reason text := h178.refusal(job, (select now from h178.clock));
begin
    if reason is null then
        return false;
    end if;
    perform setval('h178.last_refusal', array_position(h178.reasons(), reason));
    return true;
end
$$;

-- The queue point: the sealed Compose file is the last row that the enqueue transaction
-- writes before its audit entry. A refusal rolls back the job, binding, stamps and files.
create function h178.hold_queue() returns trigger language plpgsql as $$
begin
    if h178.refused(new.job_id) then
        raise exception 'the candidate delivery check refused the handoff';
    end if;
    return new;
end
$$;

create trigger h178_queue before insert on jobs.application_files
    for each row when (new.purpose = 'compose_file') execute function h178.hold_queue();

-- The release point: only the one-use release reads the sealed bytes back. A skipped
-- delete makes the Hub answer SECRET_REFUSED. A clean-up delete always passes.
create function h178.hold_release() returns trigger language plpgsql as $$
begin
    if current_query() ilike '%returning sealed%' and h178.refused(old.job_id) then
        return null;
    end if;
    return old;
end
$$;

create trigger h178_release before delete on jobs.application_files
    for each row execute function h178.hold_release();
