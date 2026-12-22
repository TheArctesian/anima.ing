-- 200 maintenance windows, 40 of each kind, each for four devices and one tag; the times of most of them are in the past or at night.
WITH planned AS (
    SELECT i, now() + (i - 150) * interval '1 day' AS at, (ARRAY['manual', 'single', 'recurring_interval', 'recurring_weekday', 'recurring_day_of_month'])[1 + i % 5] AS kind
    FROM generate_series(1, 200) i
)
INSERT INTO maintenance.windows (id, name, kind, timezone, rule)
SELECT md5('bench-window-' || i)::uuid, 'Window ' || lpad(i::text, 3, '0'), kind, (ARRAY['Asia/Singapore', 'Europe/Berlin', 'America/New_York'])[1 + i % 3],
       jsonb_build_object('kind', kind) || CASE kind
           WHEN 'manual' THEN '{}'
           WHEN 'single' THEN jsonb_build_object('startsAt', at, 'endsAt', at + interval '2 hours')
           WHEN 'recurring_interval' THEN jsonb_build_object('firstStartAt', at - interval '200 days', 'everyDays', 1 + i % 14, 'durationMinutes', 90)
           WHEN 'recurring_weekday' THEN '{"weekdays": ["sat", "sun"], "startTime": "02:00:00", "durationMinutes": 120}'
           ELSE '{"daysOfMonth": [1, 15, -1], "startTime": "03:30:00", "durationMinutes": 60}' END::jsonb
FROM planned;

INSERT INTO maintenance.window_targets (window_id, target_type, target)
SELECT md5('bench-window-' || i)::uuid, 'device', d.id::text
FROM generate_series(1, 200) i JOIN (SELECT id, row_number() OVER (ORDER BY name) - 1 AS n FROM devices.devices) d ON d.n / 4 = i % 25
UNION ALL
SELECT md5('bench-window-' || i)::uuid, 'tag', 'site-' || lpad((1 + i % 10)::text, 3, '0') FROM generate_series(1, 200) i;

VACUUM (ANALYZE) maintenance.windows, maintenance.window_targets;
