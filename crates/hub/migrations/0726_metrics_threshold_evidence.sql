ALTER TABLE metrics.daemons ADD COLUMN threshold_enrollment_generation uuid NOT NULL DEFAULT gen_random_uuid();

-- Only disposable fixtures can establish an admitted profile in this slice.
CREATE TABLE metrics.threshold_sources (
    device_id uuid NOT NULL REFERENCES devices.devices(id) ON DELETE CASCADE,
    kind text NOT NULL CHECK (kind IN ('cpu_percent', 'memory_percent')),
    generation uuid NOT NULL UNIQUE,
    device_generation uuid NOT NULL,
    enrollment_generation uuid NOT NULL,
    profile text NOT NULL CHECK (profile = 'disposable'),
    enabled_at timestamptz NOT NULL,
    clock_floor timestamptz NOT NULL,
    sealed_through timestamptz,
    PRIMARY KEY (device_id, kind),
    CHECK (clock_floor >= enabled_at)
);

CREATE TABLE metrics.threshold_slots (
    generation uuid NOT NULL REFERENCES metrics.threshold_sources(generation) ON DELETE CASCADE,
    endpoint timestamptz NOT NULL,
    received_at timestamptz NOT NULL,
    value integer NOT NULL CHECK (value BETWEEN 0 AND 1000000),
    PRIMARY KEY (generation, endpoint),
    CHECK (received_at >= endpoint),
    CHECK (mod(EXTRACT(epoch FROM endpoint), 10) = 0)
);
