-- An independent random namespace for this hub. This is not an enrollment secret.
CREATE TABLE devices.map_scope (
    singleton boolean PRIMARY KEY CHECK (singleton),
    scope bytea NOT NULL CHECK (octet_length(scope) = 32)
);
INSERT INTO devices.map_scope VALUES (true, uuid_send(gen_random_uuid()) || uuid_send(gen_random_uuid()));

CREATE TABLE devices.map_network (
    device_id uuid PRIMARY KEY REFERENCES devices.map_reporting(device_id) ON DELETE CASCADE,
    observed_at timestamptz NOT NULL,
    token bytea CHECK (octet_length(token) = 32),
    joined_at timestamptz NOT NULL
);
CREATE INDEX map_network_token ON devices.map_network(token) WHERE token IS NOT NULL;

ALTER TABLE devices.map_reporting
    ADD COLUMN share_since timestamptz,
    ADD COLUMN signed_fix_at timestamptz,
    ADD COLUMN network_reject_through timestamptz;
UPDATE devices.map_reporting SET network_reject_through=reject_through WHERE withdrawn;
