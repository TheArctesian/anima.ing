-- This registry is explicitly seeded only in a disposable Hub fixture. A daemon's
-- signature or its reported metric names do not select a profile.
CREATE TABLE metrics.threshold_fixture_profiles (
    device_id uuid PRIMARY KEY REFERENCES devices.devices(id) ON DELETE CASCADE,
    generation uuid NOT NULL UNIQUE,
    device_generation uuid NOT NULL,
    enrollment_generation uuid NOT NULL,
    admitted_at timestamptz NOT NULL
);

ALTER TABLE metrics.threshold_sources ADD COLUMN fixture_profile_generation uuid
    REFERENCES metrics.threshold_fixture_profiles(generation) ON DELETE CASCADE;
