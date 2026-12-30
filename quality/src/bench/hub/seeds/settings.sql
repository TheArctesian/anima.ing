-- The SSH settings that the fleet leaves out for the 50 devices with no metrics: the hub does not see a device without them, and each push
-- or probe of its checks fails. Off, as for a device that nobody signs in to.
INSERT INTO devices.ssh_settings (device_id, enabled, port, username, auth, configured)
SELECT d.id, false, 22, 'anima', 'private_key', false
FROM devices.devices d WHERE NOT EXISTS (SELECT 1 FROM devices.ssh_settings s WHERE s.device_id = d.id);
ANALYZE devices.ssh_settings;
