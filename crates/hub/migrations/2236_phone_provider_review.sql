-- A fresh offer from the same personal runner is required at both ends.
alter table agent_threads.start_offers
    add column missing_tools text[] not null default '{}',
    add column tools_enrollment uuid,
    add column reviewed_tool text,
    add column reviewed_until timestamptz;

-- Recover outstanding deliveries on another device without exposing prompts.
create index pending_phone_deliveries_idx on agent_threads.commands
    (device_id, workspace, generation, principal, (payload->'action'->>'thread'))
    where state in ('queued','offered','unresolved') and payload->'action'->>'call'='send';

create view agent_threads.pending_phone_deliveries as
select c.device_id, c.workspace, c.generation, c.principal, c.request,
       c.payload->'action'->>'thread' as thread
from agent_threads.commands c
join agent_threads.workspace_owners o using(device_id,workspace,principal)
where o.phone_project is not null and not o.deleted and c.state in ('queued','offered','unresolved')
  and c.payload->'action'->>'call'='send';
