-- Rules are a separate device threshold resource, never a generic Check or Maintenance.
CREATE TABLE checks.threshold_rules (
    id uuid PRIMARY KEY,
    device_id uuid NOT NULL REFERENCES devices.devices(id) ON DELETE CASCADE,
    kind text NOT NULL CHECK (kind IN ('cpu_percent', 'memory_percent')),
    threshold_basis_points integer NOT NULL CHECK (threshold_basis_points BETWEEN 1 AND 10000),
    source_generation uuid NOT NULL,
    revision uuid NOT NULL,
    evaluation_epoch uuid NOT NULL,
    collected_at timestamptz,
    window_end timestamptz,
    observed_slots smallint NOT NULL DEFAULT 0 CHECK (observed_slots BETWEEN 0 AND 18),
    minute_sums bigint[] NOT NULL DEFAULT ARRAY[NULL, NULL, NULL]::bigint[]
        CHECK (cardinality(minute_sums) = 3),
    observation text NOT NULL DEFAULT 'unknown' CHECK (observation IN ('unknown', 'mixed', 'above', 'below')),
    destination_ids uuid[] NOT NULL CHECK (cardinality(destination_ids) <= 8),
    mute_epoch uuid,
    mute_until timestamptz,
    current_notice_pending boolean NOT NULL DEFAULT false,
    retired_at timestamptz,
    UNIQUE (device_id, kind),
    CHECK ((mute_epoch IS NULL) = (mute_until IS NULL)),
    CHECK (NOT current_notice_pending OR mute_epoch IS NOT NULL),
    CHECK (collected_at IS NOT NULL OR (window_end IS NULL AND observation = 'unknown'))
);

CREATE TABLE checks.threshold_incidents (
    id uuid PRIMARY KEY,
    rule_id uuid NOT NULL REFERENCES checks.threshold_rules(id) ON DELETE CASCADE,
    evaluation_epoch uuid NOT NULL,
    opened_window_end timestamptz NOT NULL,
    closed_at timestamptz,
    UNIQUE (id, rule_id, evaluation_epoch),
    closure text CHECK (closure IN ('recovery', 'retired')),
    CHECK ((closed_at IS NULL) = (closure IS NULL))
);

CREATE UNIQUE INDEX threshold_one_active_incident
    ON checks.threshold_incidents (rule_id) WHERE closed_at IS NULL;
