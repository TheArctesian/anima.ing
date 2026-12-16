-- TH232. A shared provider is usable only by this owner, generation and pair
-- of enrollments. Keep the denial after expiry so local fallback cannot revive it.
create table agent_threads.provider_grants (
    device_id uuid not null,
    workspace uuid not null,
    generation bigint not null,
    principal uuid not null,
    program text not null check (program in ('codex','claude_code')),
    source uuid not null check (source <> device_id),
    source_enrollment uuid not null,
    target_enrollment uuid not null,
    session uuid not null unique,
    confirmed boolean not null default false,
    revoked boolean not null default false,
    pending_until timestamptz not null default statement_timestamp()+interval '1 minute',
    expires_at timestamptz not null,
    primary key (device_id,workspace,program),
    foreign key (device_id,workspace) references agent_threads.workspaces on delete cascade
);
create index provider_grants_source on agent_threads.provider_grants(source) where not revoked;

create view agent_threads.live_provider_grants as
select g.* from agent_threads.provider_grants g
join bots.sign_in_sources s on s.device_id=g.source and s.program=g.program
join metrics.daemons d on d.device_id=g.device_id and d.threshold_enrollment_generation=g.target_enrollment
join metrics.daemons f on f.device_id=g.source and f.threshold_enrollment_generation=g.source_enrollment
where not g.revoked and s.state='signed_in' and s.copy='permitted'
  and least(d.expires_at,f.expires_at,g.expires_at)>statement_timestamp();

-- A stop, interruption or file removal must remain possible after revocation.
-- Follow-up commands identify a thread, whose original start identifies the program.
create function agent_threads.provider_allowed(target uuid, project uuid, gen bigint, actor uuid, action jsonb)
returns boolean language sql stable as $$
    select coalesce(action->>'call' in ('stop','interrupt','unattach'),false) or not exists (
        select from agent_threads.provider_grants g
        where g.device_id=target and g.workspace=project and g.generation=gen
        and g.program is not distinct from coalesce(
            case when action->>'call'='start' then action->>'program' end,
            (select c.payload->'action'->>'program' from agent_threads.commands c
             where c.device_id=target and c.workspace=project and c.generation=gen
             and c.request::text=action->>'thread' and c.payload->'action'->>'call'='start'),
            g.program)
        and not exists (select from agent_threads.live_provider_grants v
            where v.session=g.session and v.confirmed and v.principal=actor)
    )
$$;
