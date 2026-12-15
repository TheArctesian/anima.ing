CREATE TABLE devices.map_groups (
    device_id uuid PRIMARY KEY REFERENCES devices.devices(id) ON DELETE CASCADE,
    name text NOT NULL CHECK (char_length(name) <= 48)
);

CREATE TABLE devices.map_fixes (
    device_id uuid PRIMARY KEY REFERENCES metrics.daemons(device_id) ON DELETE CASCADE,
    observed_at timestamptz NOT NULL,
    latitude double precision,
    longitude double precision,
    accuracy double precision,
    CHECK (num_nonnulls(latitude, longitude, accuracy) IN (0, 3)),
    CHECK (latitude BETWEEN -85 AND 85 AND longitude BETWEEN -180 AND 180 AND accuracy >= 0)
);
