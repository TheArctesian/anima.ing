WITH fleet AS (
    INSERT INTO devices.devices (id, site_id, name, host, kind, os, maintenance, created_at, updated_at)
    SELECT ('0190a000-0000-7000-8003-' || lpad(n::text, 12, '0'))::uuid,
           '0190a000-0000-7000-8001-000000000001', 'node-' || n, 'node-' || n || '.invalid',
           'server', 'linux', false, '2026-11-01T00:00:00Z', '2026-11-01T00:00:00Z'
    FROM generate_series(1, 996) n RETURNING id
)
INSERT INTO metrics.daemons (device_id, token_sha256, expires_at)
SELECT id, sha256(uuid_send(id)), '2027-01-01T00:00:00Z' FROM fleet;

INSERT INTO devices.map_reporting (device_id, capable, seen_at)
SELECT device_id, true, '2026-11-04T09:00:00Z' FROM metrics.daemons ON CONFLICT DO NOTHING;

INSERT INTO devices.map_network (device_id, observed_at, token, joined_at)
SELECT device_id, seen_at, sha256('lan-a'), seen_at FROM devices.map_reporting ON CONFLICT DO NOTHING;

INSERT INTO devices.map_placements (device_id, pin_name, pin_latitude, pin_longitude)
SELECT device_id, 'Lab', 35, 55 FROM metrics.daemons;
