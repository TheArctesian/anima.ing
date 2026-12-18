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
    check (expires_at > sealed_at and expires_at <= sealed_at + interval '5 minutes'),
    -- A repository receipt pins each of branch, commit and path; a text receipt pins none.
    check ((repository_id is null) = (branch is null) and (repository_id is null) = (commit_sha is null)
           and (repository_id is null) = (path is null))
);

-- The handoff mark. The proposal writes it as a member of the immutable parameters of the job,
-- in the same insert as the job. The Hub of today reads those parameters with a wire type that
-- refuses a member that it does not know, so the model writes the mark here, in the same
-- statement as the job (trigger h178_mark). The tests never delete a mark.
create table h178.marks (job_id uuid primary key references jobs.jobs(id) on delete cascade);

create function h178.mark() returns trigger language plpgsql as $$
begin
    if exists (select 1 from h178.receipts r
               where r.application_id = (new.parameters->>'application')::uuid) then
        insert into h178.marks values (new.id);
    end if;
    return null;
end
$$;

create trigger h178_mark after insert on jobs.jobs
    for each row when (new.work_type = 'application_apply') execute function h178.mark();

create function h178.reasons() returns text[] language sql immutable as $$
    select array['handoff_unproven', 'expired', 'owner_changed', 'requester_withdrawn', 'service_changed',
                 'machine_changed', 'source_unproven', 'source_moved', 'source_substituted',
                 'environment_changed']
$$;

-- The first failed pin of a handoff job, or null. A job with no mark is ordinary operator
-- work and keeps the existing K10 rules. A marked job with no receipt is refused (fail closed).
-- Model differences from the proposal (Section 11 of the record): no row is locked, and one row
-- of h178.receipts stands in for both the receipt and the stamp of the job.
create function h178.refusal(job uuid, at timestamptz) returns text language sql stable as $$
    select case
        when mk.job_id is null then null
        when r.application_id is null then 'handoff_unproven'
        when r.expires_at <= at then 'expired'
        when o.id is null or exists (select 1 from access.api_tokens x
                                     where x.id = r.requester_id and x.operator_id <> r.operator_id)
            then 'owner_changed'
        when t.id is null then 'requester_withdrawn'
        when b.application_id is null then 'service_changed'
        when m.device_id is null then 'machine_changed'
        when r.repository_id is not null and s.job_id is null then 'source_unproven'
        when r.repository_id is not null and s.commit_sha is distinct from r.commit_sha
            then 'source_moved'
        when (r.repository_id is not null
              and (s.repository_id is distinct from r.repository_id
                   or s.path is distinct from r.path))
             or j.parameters->>'fileSha256' is distinct from r.file_sha256 then 'source_substituted'
        when j.parameters->>'environmentSha256' is distinct from r.environment_sha256
            then 'environment_changed'
    end
    from jobs.jobs j
    left join h178.marks mk on mk.job_id = j.id
    left join h178.receipts r on r.application_id = (j.parameters->>'application')::uuid
    left join access.operators o on o.id = r.operator_id
    -- The requester rules of the H75 check (placement.rs `current`).
    left join access.api_tokens t on t.id = r.requester_id and t.operator_id = r.operator_id
        and t.scope = 'write' and (t.expires_at is null or t.expires_at > at)
        and (t.idle_seconds is null or t.last_used_at + t.idle_seconds * interval '1 second' > at)
        and ((t.kind = 'api_key' and 'HOSTING_REQUEST' = any(t.permissions))
             or t.kind in ('login', 'command_line', 'browser'))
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
-- writes before its audit entry (application_apply/prepare.rs: the job, the history and
-- source stamps, then the files). A refusal rolls back the job, binding, stamps and files.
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

-- The release point: only the one-use release reads the sealed bytes back, with the statement
-- `DELETE ... RETURNING sealed` of store/application_files.rs `take`. A skipped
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
