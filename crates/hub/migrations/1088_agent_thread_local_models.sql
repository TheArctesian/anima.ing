-- Keep old claim producers fail-closed. An old daemon cannot interpret local_ask.
ALTER TABLE agent_threads.launches
    DROP CONSTRAINT launches_access_check,
    ADD COLUMN local_model text,
    ADD CONSTRAINT launches_access_check CHECK (
        (local_model IS NULL AND access IN ('full_access', 'accept_edits', 'ask', 'plan'))
        OR (local_model IS NOT NULL AND access = 'local_ask'
            AND placement = 'node' AND NOT unattended AND session IS NULL
            AND octet_length(local_model) <= 255
            AND local_model ~ '^@(ollama|lmstudio)/[a-zA-Z0-9][a-zA-Z0-9._:/-]*$')
    );
