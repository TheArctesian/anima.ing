-- Cloud models: the providers that the operator connected (MGW-018, MGW-019). The key is in
-- credentials.source_secrets, sealed with the address that it was given for.
CREATE SCHEMA model_gateway;

CREATE TABLE model_gateway.upstreams (
    id uuid PRIMARY KEY,
    name text NOT NULL CHECK (name ~ '^[a-z0-9]([a-z0-9-]{0,30}[a-z0-9])?$'),
    kind text NOT NULL CHECK (kind IN ('openai_compatible', 'anthropic', 'bedrock', 'foundry')),
    place text NOT NULL,
    secret_id uuid NOT NULL,
    -- When the operator agreed that prompts go through the hub to this provider (MGW-022).
    agreed_at timestamptz NOT NULL,
    connected_at timestamptz NOT NULL,
    -- The models that the operator offers to programs, by their names at the provider (MGW-007).
    models text[] NOT NULL DEFAULT '{}',
    UNIQUE (name)
);
