-- A synthetic registry for the disposable Hub. Ordinary channels acquire no threshold
-- authority by existing, and the ordinary dispatcher cannot see these intents.
CREATE TABLE notifications.threshold_fixture_destinations (
    channel_id uuid PRIMARY KEY REFERENCES notifications.channels(id) ON DELETE CASCADE,
    grant_id uuid NOT NULL UNIQUE
);

CREATE TABLE notifications.threshold_fixture_intents (
    id uuid PRIMARY KEY,
    channel_id uuid NOT NULL,
    destination_grant uuid NOT NULL,
    rule_id uuid NOT NULL REFERENCES checks.threshold_rules(id) ON DELETE CASCADE,
    evaluation_epoch uuid NOT NULL,
    rule_revision uuid NOT NULL,
    source_generation uuid NOT NULL,
    incident_id uuid NOT NULL,
    kind text NOT NULL CHECK (kind IN ('opened', 'current', 'recovery')),
    mute_epoch uuid,
    window_end timestamptz NOT NULL,
    decided_at timestamptz NOT NULL,
    discarded_at timestamptz,
    fixture_observed_at timestamptz,
    FOREIGN KEY (incident_id, rule_id, evaluation_epoch)
        REFERENCES checks.threshold_incidents(id, rule_id, evaluation_epoch) ON DELETE CASCADE,
    CHECK ((kind = 'current') = (mute_epoch IS NOT NULL)),
    CHECK (discarded_at IS NULL OR fixture_observed_at IS NULL),
    UNIQUE NULLS NOT DISTINCT (
        rule_id, evaluation_epoch, incident_id, kind, mute_epoch, channel_id
    )
);
