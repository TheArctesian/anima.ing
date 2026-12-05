CREATE TABLE compute.model_address_uses (
    id uuid PRIMARY KEY,
    computer_id uuid NOT NULL REFERENCES devices.devices (id) ON DELETE CASCADE,
    started_at timestamptz NOT NULL,
    duration_ms bigint NOT NULL CHECK (duration_ms >= 0),
    first_byte_ms bigint CHECK (first_byte_ms BETWEEN 0 AND duration_ms),
    endpoint text NOT NULL CHECK (endpoint IN ('chat_completions', 'messages')),
    model text NOT NULL,
    resolved_model text,
    tag text,
    copy_id uuid,
    node_id uuid REFERENCES devices.devices (id) ON DELETE CASCADE,
    choice text CHECK (choice IN ('named', 'loaded', 'most_free_memory')),
    waited_ms bigint NOT NULL CHECK (waited_ms BETWEEN 0 AND duration_ms),
    input_tokens bigint CHECK (input_tokens >= 0),
    output_tokens bigint CHECK (output_tokens >= 0),
    outcome text NOT NULL,
    CHECK ((resolved_model IS NULL) = (tag IS NULL) AND (tag IS NULL) = (copy_id IS NULL)),
    CHECK (resolved_model IS NULL OR node_id IS NOT NULL)
);

CREATE INDEX model_address_uses_by_computer
    ON compute.model_address_uses (computer_id, started_at DESC);

CREATE TABLE compute.model_address_usage_drops (
    computer_id uuid NOT NULL REFERENCES devices.devices (id) ON DELETE CASCADE,
    batch_hash bytea NOT NULL CHECK (octet_length(batch_hash) = 32),
    dropped integer NOT NULL CHECK (dropped > 0),
    reported_at timestamptz NOT NULL,
    PRIMARY KEY (computer_id, batch_hash)
);
