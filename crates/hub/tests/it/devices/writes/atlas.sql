-- Two independent observers and two receivers on the same physical network.
-- Match the fixed clock in devices/harness.rs.
INSERT INTO metrics.daemons (device_id, token_sha256, expires_at)
SELECT id, sha256(uuid_send(id)), '2027-01-01T00:00:00Z'
FROM devices.devices ORDER BY id LIMIT 4;

INSERT INTO devices.map_reporting (device_id, capable, seen_at, share_location, signed_fix_at)
SELECT device_id, true, '2026-11-04T09:00:00Z', false, NULL FROM metrics.daemons;

INSERT INTO devices.map_network (device_id, observed_at, token, joined_at)
SELECT device_id, seen_at, sha256('lan-a'), seen_at - interval '1 minute'
FROM devices.map_reporting;

INSERT INTO devices.map_fixes (device_id, observed_at, latitude, longitude, accuracy, source)
SELECT device_id, seen_at, 53.35, -6.26, 12, 'gps'
FROM devices.map_reporting ORDER BY device_id LIMIT 2;

UPDATE devices.map_reporting SET share_location = true, signed_fix_at = seen_at
WHERE device_id IN (SELECT device_id FROM devices.map_fixes);
