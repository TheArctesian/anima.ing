-- Explicit local routes permit either an attended resume or a fresh scheduled node run.
ALTER TABLE agent_threads.launches
    DROP CONSTRAINT launches_access_check,
    ADD CONSTRAINT launches_access_check CHECK (
        (local_model IS NULL AND access IN ('full_access', 'accept_edits', 'ask', 'plan'))
        OR (local_model IS NOT NULL AND access = 'local_ask'
            AND placement = 'node' AND (NOT unattended OR session IS NULL)
            AND octet_length(local_model) <= 255
            AND local_model ~ '^@(ollama|lmstudio)/[a-zA-Z0-9][a-zA-Z0-9._:/-]*$')
    );

ALTER TABLE agent_threads.session_references
    ADD COLUMN local_model text CHECK (
        octet_length(local_model) <= 255
        AND local_model ~ '^@(ollama|lmstudio)/[a-zA-Z0-9][a-zA-Z0-9._:/-]*$'
    );
