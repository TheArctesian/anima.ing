INSERT INTO metrics.daemons (device_id, token_sha256, expires_at)
SELECT id, sha256(uuid_send(id)), '2027-01-01T00:00:00Z'
FROM devices.devices ORDER BY id LIMIT 2;

INSERT INTO devices.map_fixes (device_id, observed_at, latitude, longitude, accuracy, source)
SELECT device_id, '2026-11-04T09:00:00Z', 53.35, -6.26, 12, 'gps' FROM metrics.daemons;

INSERT INTO devices.map_opt_out VALUES ('0190a000-0000-7000-8002-000000000002');
INSERT INTO devices.map_placements (device_id, pin_name, pin_latitude, pin_longitude)
SELECT device_id, 'Lab', 35.5, 55 FROM devices.map_opt_out;
