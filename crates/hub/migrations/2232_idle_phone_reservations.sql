-- Only never-delivered phone setup can leave the active inventory.
-- Keep ownership, project uniqueness and the full idempotency history.
CREATE VIEW agent_threads.idle_phone_reservations AS
SELECT w.device_id, w.workspace, max(r.expires_at) AS last_expiry
FROM agent_threads.workspace_owners w
JOIN agent_threads.workspace_requests r USING (device_id, workspace)
WHERE NOT w.deleted AND w.phone_project IS NOT NULL
  AND NOT EXISTS (
      SELECT FROM agent_threads.workspaces live
      WHERE live.device_id=w.device_id AND live.workspace=w.workspace
  )
GROUP BY w.device_id, w.workspace
HAVING bool_and(r.state='expired' AND r.receipt IS NULL
    AND (r.payload->'action'->>'kind') IS NOT DISTINCT FROM 'prepare'
    AND r.checkout_binding IS NULL AND r.payload->'action'->>'source' IS NULL);

CREATE INDEX workspace_requests_latest
    ON agent_threads.workspace_requests (device_id, workspace, created_at DESC, request DESC);
