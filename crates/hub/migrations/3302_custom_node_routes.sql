-- CH24. Ports here are identifiers only. The node authorizes the actual connection.
CREATE FUNCTION agent_threads.valid_local_model(id text) RETURNS boolean
LANGUAGE sql IMMUTABLE STRICT AS $$
    SELECT octet_length(id) <= 255 AND CASE
        WHEN id ~ '^@local/[1-9][0-9]{3,4}/[A-Za-z0-9][A-Za-z0-9._:/-]*$' THEN
            split_part(id, '/', 2)::integer BETWEEN 1024 AND 65535
            AND split_part(id, '/', 2) NOT IN ('1234', '11434')
            AND strpos(id, '://') = 0
        ELSE id ~ '^@(ollama|lmstudio)/[A-Za-z0-9][A-Za-z0-9._:/-]*$'
    END
$$;

ALTER TABLE agent_threads.launches
    DROP CONSTRAINT launches_access_check,
    ADD CONSTRAINT launches_access_check CHECK (
        (local_model IS NULL AND access IN ('full_access', 'accept_edits', 'ask', 'plan'))
        OR (local_model IS NOT NULL AND access = 'local_ask'
            AND placement = 'node' AND (NOT unattended OR session IS NULL)
            AND agent_threads.valid_local_model(local_model))
    );

ALTER TABLE agent_threads.session_references
    DROP CONSTRAINT session_references_local_model_check,
    ADD CONSTRAINT session_references_local_model_check CHECK (agent_threads.valid_local_model(local_model));

ALTER TABLE bots.bots
    DROP CONSTRAINT bots_local_model,
    ADD CONSTRAINT bots_local_model CHECK (local_model IS NULL OR (
        device_id IS NOT NULL AND NOT any_device AND agent_threads.valid_local_model(local_model)
    ));
