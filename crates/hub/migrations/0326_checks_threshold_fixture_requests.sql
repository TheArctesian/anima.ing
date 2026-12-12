-- A preparation is only a reviewed resource proposal. It creates no rule or intent.
CREATE TABLE checks.threshold_fixture_requests (
    id uuid PRIMARY KEY,
    credential_id uuid NOT NULL REFERENCES access.api_tokens(id) ON DELETE CASCADE,
    operator_id uuid NOT NULL REFERENCES access.operators(id) ON DELETE CASCADE,
    device_id uuid NOT NULL REFERENCES devices.devices(id) ON DELETE CASCADE,
    caller_request_id uuid NOT NULL,
    revision uuid NOT NULL,
    source_profile uuid NOT NULL,
    preparation_boot bytea NOT NULL CHECK (octet_length(preparation_boot) = 32),
    preparation_until_tick bigint NOT NULL CHECK (preparation_until_tick >= 0),
    proposal jsonb NOT NULL CHECK (jsonb_typeof(proposal) = 'object' AND pg_column_size(proposal) <= 16384),
    proposal_digest bytea NOT NULL CHECK (octet_length(proposal_digest) = 32),
    created_at timestamptz NOT NULL,
    expires_at timestamptz NOT NULL,
    approved_at timestamptz,
    approved_intent_digest bytea CHECK (octet_length(approved_intent_digest) = 32),
    approved_rule_id uuid,
    approved_rule_revision uuid,
    UNIQUE (credential_id, caller_request_id),
    CHECK (expires_at > created_at AND expires_at <= created_at + interval '15 minutes'),
    CHECK ((approved_at IS NULL) = (approved_intent_digest IS NULL)),
    CHECK ((approved_at IS NULL) = (approved_rule_id IS NULL)),
    CHECK ((approved_at IS NULL) = (approved_rule_revision IS NULL))
);

CREATE INDEX threshold_fixture_pending_requests_by_owner
    ON checks.threshold_fixture_requests (credential_id, device_id, expires_at)
    WHERE approved_at IS NULL;

-- An already-reviewed rule never acquires a replacement synthetic grant of the same channel.
-- Only the rule is a foreign key: a retired grant remains retired after a channel is re-admitted.
CREATE TABLE checks.threshold_fixture_rule_destinations (
    rule_id uuid NOT NULL REFERENCES checks.threshold_rules(id) ON DELETE CASCADE,
    channel_id uuid NOT NULL,
    grant_id uuid NOT NULL,
    PRIMARY KEY (rule_id, channel_id)
);
