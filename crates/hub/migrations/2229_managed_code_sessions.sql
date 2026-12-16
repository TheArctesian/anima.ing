-- Shared selection for owner recovery and serializing phone launches. This view
-- carries identities only. Readers must bind the account, device and generation.
CREATE VIEW agent_threads.active_code_sessions AS
SELECT c.device_id, c.workspace, c.generation, c.principal, c.request, c.created_at,
       c.payload->'action'->>'program' AS program, c.state <> 'completed' AS pending
FROM agent_threads.commands c
WHERE c.payload->'action'->>'call' = 'start'
  AND (c.state IN ('queued', 'offered', 'unresolved') OR
       (c.state = 'completed' AND c.result->>'outcome' = 'started'
        AND c.result->>'thread' = c.request::text))
  AND NOT EXISTS (
    SELECT FROM agent_threads.commands s
    WHERE s.device_id = c.device_id AND s.workspace = c.workspace
      AND s.generation = c.generation AND s.principal = c.principal
      AND s.payload->'action'->>'call' = 'stop'
      AND s.payload->'action'->>'thread' = c.request::text
      AND s.state = 'completed' AND s.result->>'outcome' IN ('stopped', 'ok')
  )
  AND NOT EXISTS (
    SELECT FROM agent_threads.summaries t
    WHERE t.device_id = c.device_id AND t.runner_id = c.request AND t.state = 'stopped'
  );

CREATE INDEX managed_code_thread_commands ON agent_threads.commands
    (device_id, workspace, generation, principal, created_at DESC, request DESC)
    WHERE payload->'action'->>'call' IN ('start', 'stop');
