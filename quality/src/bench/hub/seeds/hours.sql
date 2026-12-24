-- The hour and day rows of the uptime for the time that `fleet-advance` added, which gives it minute rows only. Ingestion writes the three tables
-- together, so without them a read of whole hours finds fewer rows than on a real hub.
INSERT INTO checks.uptime_hour
SELECT check_id, date_trunc('hour', bucket), sum(up_count), sum(down_count), sum(degraded_count), sum(maintenance_count), sum(unknown_count),
       sum(response_count), avg(avg_response_ms)::real
FROM checks.uptime_minute
WHERE bucket >= (SELECT max(bucket) FROM checks.uptime_hour) + interval '1 hour'
GROUP BY check_id, date_trunc('hour', bucket);
INSERT INTO checks.uptime_day
SELECT check_id, date_trunc('day', bucket, 'UTC'), sum(up_count), sum(down_count), sum(degraded_count), sum(maintenance_count), sum(unknown_count),
       sum(response_count), avg(avg_response_ms)::real
FROM checks.uptime_hour
WHERE bucket >= (SELECT max(bucket) FROM checks.uptime_day) + interval '1 day'
GROUP BY check_id, date_trunc('day', bucket, 'UTC');
ANALYZE checks.uptime_hour, checks.uptime_day;
