-- Raw rows are kept for 28 days instead of 30, so that days of the fleet, which holds 30, are past their period. The hub keeps one day
-- more than the period. The table lists the partitions that must go, for the harness.
UPDATE retention.periods SET days = 28 WHERE subject IN ('heartbeats', 'metrics');

CREATE TABLE bench_expired_days AS
SELECT i.inhrelid::regclass::text AS partition
FROM pg_inherits i JOIN pg_class c ON c.oid = i.inhrelid
WHERE i.inhparent IN ('checks.heartbeats'::regclass, 'metrics.samples'::regclass)
  AND substring(pg_get_expr(c.relpartbound, c.oid) FROM $$TO \('([^']+)'\)$$)::timestamptz
      <= date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC' - interval '29 days';

-- The hub keeps minute rows for seven days, so a daily run deletes those of 24 hours. The oldest hours of the fleet, moved back, fill the
-- time between eight days ago and its oldest minute. A fleet that was made more than a day ago has more than 24 hours past the period.
CREATE TEMP TABLE gap AS
SELECT o.at AS oldest, o.at - (date_trunc('minute', now()) - interval '8 days') AS width
FROM (SELECT min(m.bucket) AS at FROM metrics.minute m WHERE m.series_id = (SELECT id FROM metrics.series ORDER BY id LIMIT 1)) o;
INSERT INTO metrics.minute (series_id, bucket, avg, min, max, count)
SELECT m.series_id, m.bucket - g.width, m.avg, m.min, m.max, m.count
FROM gap g JOIN metrics.minute m ON m.bucket >= g.oldest AND m.bucket < g.oldest + g.width
ON CONFLICT DO NOTHING;
INSERT INTO checks.uptime_minute (check_id, bucket, up_count, down_count, degraded_count, maintenance_count, unknown_count, response_count,
                                  avg_response_ms)
SELECT u.check_id, u.bucket - g.width, u.up_count, u.down_count, u.degraded_count, u.maintenance_count, u.unknown_count, u.response_count,
       u.avg_response_ms
FROM gap g JOIN checks.uptime_minute u ON u.bucket >= g.oldest AND u.bucket < g.oldest + g.width
ON CONFLICT DO NOTHING;
