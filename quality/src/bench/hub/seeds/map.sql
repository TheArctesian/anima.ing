-- The fleet map: a group and a placement for each device, and a fresh fix for each device with a daemon.
-- The hub hides a fix after five minutes, so time the read soon after the start.
INSERT INTO devices.map_groups (device_id, name)
SELECT id, 'Group ' || abs(hashtext(id::text)) % 30 FROM devices.devices;

INSERT INTO devices.map_placements (device_id, pin_name, pin_latitude, pin_longitude, category)
SELECT id, 'Place ' || abs(hashtext(id::text)) % 200, abs(hashtext(id::text)) % 1200 / 10.0 - 60, abs(hashtext(name)) % 3400 / 10.0 - 170,
       (ARRAY['cloud', 'server', 'workstation', 'mobile'])[1 + abs(hashtext(name)) % 4]
FROM devices.devices;

INSERT INTO devices.map_fixes (device_id, observed_at, latitude, longitude, accuracy, source)
SELECT device_id, now(), abs(hashtext(device_id::text)) % 120000 / 1000.0 - 60, abs(hashtext(device_id::text)) % 340000 / 1000.0 - 170, 25, 'network'
FROM metrics.daemons;

ANALYZE devices.map_groups, devices.map_placements, devices.map_fixes;
