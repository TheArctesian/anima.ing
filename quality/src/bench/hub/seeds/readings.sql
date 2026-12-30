-- One sample of each series at the present time. The hub shows no reading that is older than about two minutes, so a long
-- batch after one `fleet-advance` reads devices without readings; this gives each run its own fresh ones in under a second.
INSERT INTO metrics.samples (series_id, at, value)
SELECT s.id, now(), l.avg
FROM metrics.series s
CROSS JOIN LATERAL (SELECT avg FROM metrics.minute m WHERE m.series_id = s.id ORDER BY m.bucket DESC LIMIT 1) l
ON CONFLICT DO NOTHING;

UPDATE metrics.daemons SET last_batch_at = now(), stale_at = NULL;
