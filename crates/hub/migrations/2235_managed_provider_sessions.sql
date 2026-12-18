-- TH232. Record the grant used for a managed start, separately from the
-- immutable payload. A historical or local start has no inferred grant.
ALTER TABLE agent_threads.provider_grants ADD COLUMN access_id uuid NOT NULL DEFAULT gen_random_uuid();
ALTER TABLE agent_threads.commands ADD COLUMN provider_access uuid;
CREATE INDEX managed_provider_sessions ON agent_threads.commands(device_id,workspace,request)
    WHERE provider_access IS NOT NULL;

-- An inactive grant cannot be brought back to life by another login. During
-- a continuous renewal the login session changes but the access ID survives.
CREATE FUNCTION agent_threads.access_current(c agent_threads.commands)
RETURNS boolean LANGUAGE sql STABLE AS $$
  SELECT c.provider_access IS NULL OR EXISTS (
    SELECT FROM agent_threads.provider_grants g
    JOIN agent_threads.live_provider_grants v USING(session)
    WHERE g.device_id=c.device_id AND g.workspace=c.workspace AND g.generation=c.generation
      AND g.principal=c.principal AND g.access_id=c.provider_access
      AND g.program=c.payload->'action'->>'program' AND g.confirmed
  )
$$;

ALTER FUNCTION agent_threads.provider_allowed(uuid,uuid,bigint,uuid,jsonb) RENAME TO provider_available;
CREATE FUNCTION agent_threads.provider_allowed(target uuid, project uuid, gen bigint, actor uuid, action jsonb)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT agent_threads.provider_available(target,project,gen,actor,action)
      AND (coalesce(action->>'call' IN ('stop','interrupt','unattach'),false)
           OR NOT EXISTS (
             SELECT FROM agent_threads.commands c
             WHERE c.device_id=target AND c.workspace=project AND c.generation=gen
               AND c.request::text=action->>'thread' AND c.provider_access IS NOT NULL
               AND (c.principal<>actor OR NOT agent_threads.access_current(c))))
$$;
