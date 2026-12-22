-- The delivery log of a heavy user: 100,000 notifications over the last 29 days (the hub keeps 30) in the day partitions that the hub
-- makes, to five channels that were deleted later; the log has no foreign key. One in twenty failed.
SELECT notifications.ensure_day_partition(day) FROM generate_series(now() - interval '29 days', now(), interval '1 day') day;

INSERT INTO notifications.deliveries (id, channel_id, channel_name, kind, at, ok, reason, code)
SELECT md5('bench-delivery-' || i)::uuid, md5('bench-channel-' || i % 5)::uuid, 'channel-' || i % 5,
       (ARRAY['down', 'up', 'down', 'up', 'still_down', 'certificate_expiry'])[1 + i % 6], now() - i * interval '25 seconds',
       i % 20 <> 0, CASE WHEN i % 20 = 0 THEN 'http_status' END, CASE WHEN i % 20 = 0 THEN 503 ELSE 200 END
FROM generate_series(1, 100000) i;

VACUUM (ANALYZE) notifications.deliveries;
