CREATE TABLE compute.model_address_credentials (
    device_id uuid PRIMARY KEY REFERENCES devices.devices (id) ON DELETE CASCADE,
    token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    issued_at timestamptz NOT NULL,
    fetched_version integer CHECK (fetched_version > 0),
    fetched_at timestamptz,
    CHECK ((fetched_version IS NULL) = (fetched_at IS NULL))
);
