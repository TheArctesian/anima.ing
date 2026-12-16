-- Existing manually managed workspaces remain unlabelled.
ALTER TABLE agent_threads.workspace_owners ADD COLUMN phone_project jsonb;
CREATE UNIQUE INDEX workspace_phone_project
    ON agent_threads.workspace_owners (principal, device_id, phone_project)
    WHERE phone_project IS NOT NULL AND NOT deleted;
