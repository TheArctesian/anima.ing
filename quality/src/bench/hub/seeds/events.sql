-- The event log of a heavy user: 1,000,000 events over the last 88 days (inside the default 90 days), about 11,400 a day, in the
-- day partitions that the hub makes. One event in 50,000 tells of a "disk failure", so a search for it reads the whole log.
SELECT events.ensure_day_partition('event_log', day) FROM generate_series(now() - interval '88 days', now(), interval '1 day') day;

WITH machine AS (
    SELECT id, name, row_number() OVER (ORDER BY name) - 1 AS n, count(*) OVER () AS total FROM devices.devices
)
INSERT INTO events.event_log (id, at, severity, source, device_id, device_name, message, actor_kind)
SELECT md5('bench-event-' || i)::uuid, now() - i * interval '7.6 seconds',
       CASE WHEN i % 20 = 0 THEN 'error' WHEN i % 5 = 0 THEN 'warning' ELSE 'info' END,
       CASE WHEN i % 10 < 7 THEN 'check' WHEN i % 10 < 9 THEN 'session' ELSE 'device' END, m.id, m.name,
       CASE WHEN i % 50000 = 0 THEN 'The machine reported a disk failure on /dev/sda.'
            WHEN i % 10 < 7 THEN m.name || CASE WHEN i % 2 = 0 THEN ' is down' ELSE ' is up' END
            WHEN i % 10 < 9 THEN 'A terminal session to ' || m.name || ' ended after ' || i % 60 || ' minutes.'
            ELSE 'The daemon of ' || m.name || ' connected again.' END, 'hub'
FROM generate_series(1, 1000000) i JOIN machine m ON m.n = abs(hashtext('event-' || i)::bigint) % m.total;

VACUUM (ANALYZE) events.event_log;
