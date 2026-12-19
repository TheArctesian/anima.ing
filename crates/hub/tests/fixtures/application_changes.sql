-- H179 disposable model: a candidate check that binds the approval of a change of one
-- installation or adopted project to its exact preview, and a fence after an uncertain
-- engine result. This is not a migration and no Hub build reads it. sqlx applies it to one
-- throwaway test database. Triggers attach the candidate check to the real queue
-- transactions of queueApplicationRemove, queueApplicationBack and queueAdoptedApply.
-- Delete this file and crates/hub/tests/it/jobs/application_apply/changes* (the tests named
-- model) when the reviewed preview receipt and outcome fence land with their own tests
-- (T2 and T3 of docs/research/hosting/h179-change-review.md).
create schema h179;

-- What the Hub would issue as a preview receipt. The proposal returns the ID from a new K1
-- read and keeps the row in the Hub. The model makes it with h179.preview_installation or
-- h179.preview_adopted from the rows of the test Hub.
create table h179.previews (
    id uuid primary key,
    kind text not null check (kind in ('remove', 'back', 'adopted')),
    device_id uuid not null,
    application_id uuid,
    generation uuid,
    project text,
    adoption text,
    -- The flags of a removal that the preview shows.
    volumes boolean,
    images boolean,
    observed_at timestamptz not null,
    -- The receipt: the one job that the approval of this preview queued.
    job_id uuid unique,
    check ((kind = 'adopted') = (project is not null)
           and (kind = 'adopted') = (adoption is not null)
           and (kind = 'adopted') = (application_id is null)
           and (kind = 'adopted') = (generation is null)
           and (kind = 'remove') = (volumes is not null)
           and (kind = 'remove') = (images is not null))
);

-- The preview that the next approval names. The proposal sends the preview ID in the input
-- of the mutation. The real mutations have no such member, so the test writes it here before
-- the mutation and deletes it after. With no row, the job is ordinary work of today.
create table h179.approval (preview_id uuid primary key);

-- Version-changing host work that a machine claimed and that ended with no result: the Hub
-- cannot know what the engine did. The trigger h179_uncertain writes each row.
create table h179.uncertain (
    job_id uuid primary key,
    work_type text not null,
    device_id uuid not null,
    application_id uuid,
    generation uuid,
    project text,
    ended_at timestamptz not null
);

create function h179.reasons() returns text[] language sql immutable as $$
    select array['preview_missing', 'preview_mismatch', 'preview_used', 'expired',
                 'installation_changed', 'adoption_changed', 'outcome_unknown']
$$;

-- A sequence ignores rollback. A refused transaction rolls back, so this index of
-- h179.reasons() is the only record of the reason that it leaves for the test.
create sequence h179.last_refusal minvalue 1 maxvalue 100;

create function h179.refuse(reason text) returns void language plpgsql as $$
begin
    perform setval('h179.last_refusal', array_position(h179.reasons(), reason));
    raise exception 'the candidate change check refused the approval';
end
$$;

-- A preview of the current binding: its device and installation lifetime (H82 generation),
-- and for a removal the flags $5 (volumes) and $6 (images). A preview of a rollback needs a
-- verified installation, as R-886 needs at the queue.
create function h179.preview_installation(text, uuid, uuid, timestamptz, boolean, boolean)
returns uuid language sql as $$
    insert into h179.previews
        (id, kind, device_id, application_id, generation, volumes, images, observed_at)
    select gen_random_uuid(), $1, b.device_id, b.application_id, b.history_generation, $5, $6, $4
    from jobs.application_machines b
    where b.application_id = $2 and b.device_id = $3 and ($1 <> 'back' or b.history_installed)
    returning id
$$;

-- The folder and files that the machine last reported for one adopted project. It stands in
-- for an adoption revision that the machine owner records (Section 5.3 of the record).
create function h179.adoption(uuid, text) returns text language sql stable as $$
    select md5((entry - 'name')::text)
    from jobs.adopted_lists list, jsonb_array_elements(list.projects) entry
    where list.device_id = $1 and entry->>'name' = $2
$$;

create function h179.preview_adopted(uuid, text, timestamptz) returns uuid language sql as $$
    insert into h179.previews (id, kind, device_id, project, adoption, observed_at)
    select gen_random_uuid(), 'adopted', $1, $2, h179.adoption($1, $2), $3
    where h179.adoption($1, $2) is not null
    returning id
$$;

-- An uncertain outcome holds the subject until a preview made after it. A rollback also needs
-- a settled apply of the installation after it: only the machine knows which images it keeps.
create function h179.unknown(h179.previews, uuid, uuid) returns boolean language sql stable as $$
    select exists (
        select 1 from h179.uncertain u
        where u.device_id = $1.device_id
          and (($1.kind = 'adopted' and u.project = $1.project)
               or (u.application_id = $1.application_id and u.generation = $2))
          and (u.ended_at >= $1.observed_at
               or ($1.kind = 'back' and not exists (
                   select 1 from jobs.jobs a
                   where a.work_type = 'application_apply' and a.state = 'done'
                     and a.machine_id = u.device_id and a.id <> $3
                     and a.parameters->>'application' = u.application_id::text
                     and a.ended_at > u.ended_at))))
$$;

-- The queue point of a removal and a rollback: the history stamp is the first row that names
-- the device and generation of the job, after the device lock and before the audit entry
-- (hosting.rs enqueue_application_remove, hosting/back.rs). A refusal rolls back the job.
create function h179.hold_installation() returns trigger language plpgsql as $$
declare
    p h179.previews;
    queued jobs.jobs;
    reason text;
begin
    if not exists (select 1 from h179.approval) or new.kind not in ('remove', 'back') then
        return new;
    end if;
    select * into p from h179.previews where id = (select preview_id from h179.approval);
    select * into queued from jobs.jobs where id = new.job_id;
    reason := case
        when p.id is null then 'preview_missing'
        when p.kind <> new.kind or p.application_id <> new.application_id then 'preview_mismatch'
        when p.kind = 'remove'
             and (p.volumes, p.images) is distinct from
                 ((queued.parameters->>'volumes')::boolean, (queued.parameters->>'images')::boolean)
            then 'preview_mismatch'
        when p.job_id is not null then 'preview_used'
        when queued.created_at >= p.observed_at + interval '5 minutes' then 'expired'
        when p.device_id <> new.device_id or p.generation <> new.generation
            then 'installation_changed'
        when h179.unknown(p, new.generation, new.job_id) then 'outcome_unknown'
    end;
    if reason is not null then
        perform h179.refuse(reason);
    end if;
    update h179.previews set job_id = new.job_id where id = p.id;
    return new;
end
$$;

create trigger h179_installation before insert on jobs.application_history_work
    for each row execute function h179.hold_installation();

-- The queue point of an adopted project: the job row itself, before the audit entry
-- (hosting/adopted.rs). A refusal rolls back the job.
create function h179.hold_adopted() returns trigger language plpgsql as $$
declare
    p h179.previews;
    reason text;
begin
    if not exists (select 1 from h179.approval) then
        return null;
    end if;
    select * into p from h179.previews where id = (select preview_id from h179.approval);
    reason := case
        when p.id is null then 'preview_missing'
        when p.kind <> 'adopted' or p.device_id <> new.machine_id
             or p.project <> new.parameters->>'project' then 'preview_mismatch'
        when p.job_id is not null then 'preview_used'
        when new.created_at >= p.observed_at + interval '5 minutes' then 'expired'
        when h179.adoption(new.machine_id, p.project) is distinct from p.adoption
            then 'adoption_changed'
        when h179.unknown(p, null, new.id) then 'outcome_unknown'
    end;
    if reason is not null then
        perform h179.refuse(reason);
    end if;
    update h179.previews set job_id = new.id where id = p.id;
    return null;
end
$$;

create trigger h179_adopted after insert on jobs.jobs
    for each row when (new.work_type = 'adopted_apply') execute function h179.hold_adopted();

-- The fence: a claimed item that changes Docker and ends `orphan` has an unknown outcome
-- (K10 Section 7, "The end of a container item"). An item that no machine claimed (attempt 0)
-- did nothing, so it is not marked.
create function h179.mark_uncertain() returns trigger language plpgsql as $$
begin
    insert into h179.uncertain
        (job_id, work_type, device_id, application_id, generation, project, ended_at)
    select new.id, new.work_type, new.machine_id, w.application_id, w.generation,
           new.parameters->>'project', new.ended_at
    from (select 1) one
    left join jobs.application_history_work w on w.job_id = new.id;
    return null;
end
$$;

create trigger h179_uncertain after update on jobs.jobs
    for each row when (new.state = 'failed' and new.reason = 'orphan' and new.attempt >= 1
                       and old.state in ('claimed', 'preparing', 'running', 'finishing')
                       and new.work_type in ('application_apply', 'application_back',
                                             'application_remove', 'adopted_apply'))
    execute function h179.mark_uncertain();
