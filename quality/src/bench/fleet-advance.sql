-- Moves the "now" of a fleet built by fleet.sql forward to :new_anchor (default: the current UTC minute), so that the
-- hub, which reads "the latest" relative to its clock, finds fresh data. It adds the rows of the gap and nothing else:
--   raw heartbeats and raw samples, the minute aggregates (uptime_minute, metrics.minute), and the freshness columns
--   (checks.last_beat_at, next_due_at, status, failures; daemons.last_batch_at). Hour and day aggregates are not
--   extended (a gap of some hours is not a chart bucket of them). Use it for a gap of hours, not for weeks.
--   psql -v ON_ERROR_STOP=1 [-v new_anchor='2026-12-15 04:00:00+00'] -f advance.sql <database>
-- Same hashes as fleet.sql, but the row numbers are recovered from the ids (hashtext), so the new beats are not the
-- rows that fleet.sql would have made for the same time; they are plausible and deterministic.
\set ON_ERROR_STOP on
\timing on
\if :{?new_anchor} \else
SELECT to_char(date_trunc('minute', now()) AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS"+00"') AS new_anchor \gset
\endif
SELECT substring(obj_description('devices.sites'::regclass) from 'anchor=(.*)$') AS old_anchor \gset
\echo == advance :old_anchor -> :new_anchor
SET synchronous_commit = off;

DROP SCHEMA IF EXISTS fleet_tmp CASCADE;
CREATE SCHEMA fleet_tmp;
CREATE FUNCTION fleet_tmp.h(a bigint, b bigint) RETURNS bigint LANGUAGE sql IMMUTABLE PARALLEL SAFE
AS $$ SELECT abs(hashint8(a * 1000003 + b)::bigint) % 1000000 $$;
CREATE FUNCTION fleet_tmp.val(lo float8, hi float8, kind text, boot_e bigint, idx bigint, e bigint) RETURNS float8
LANGUAGE sql IMMUTABLE PARALLEL SAFE
AS $$ SELECT CASE WHEN kind = 'uptime_seconds' THEN (e - boot_e)::float8 ELSE lo + (hi - lo) * fleet_tmp.h(idx, e) / 1000000.0 END $$;
CREATE TABLE fleet_tmp.cfg AS SELECT extract(epoch FROM :'old_anchor'::timestamptz)::bigint AS old_e,
                                     extract(epoch FROM :'new_anchor'::timestamptz)::bigint AS new_e;
CREATE TABLE fleet_tmp.chk AS
SELECT c.id, hashtext(c.id::text)::bigint AS idx, c.interval_seconds AS interval_s,
       extract(epoch FROM c.last_beat_at)::bigint % c.interval_seconds AS offset_s
FROM checks.checks c WHERE c.type <> 'group' AND c.last_beat_at IS NOT NULL;
CREATE TABLE fleet_tmp.ser AS
SELECT s.id, hashtext(s.id::text)::bigint AS idx, s.kind, kr.lo, kr.hi, CASE WHEN d.metrics_source = 'ssh' THEN 30 ELSE 10 END AS interval_s,
       (SELECT old_e FROM fleet_tmp.cfg) - 20 * 86400 - substr(d.name, 8)::bigint AS boot_e
FROM metrics.series s JOIN devices.devices d ON d.id = s.device_id
JOIN (VALUES ('cpu_percent', 2.0, 90.0), ('memory_percent', 20.0, 85.0), ('memory_bytes', 2e9, 16e9), ('disk_percent', 40.0, 70.0),
             ('disk_bytes', 1e11, 5e11), ('network_in_bps', 0.0, 5e7), ('network_out_bps', 0.0, 2e7), ('uptime_seconds', 0.0, 0.0),
             ('load_1', 0.0, 4.0), ('load_5', 0.0, 3.0), ('load_15', 0.0, 2.0), ('disk_read_bps', 0.0, 1e8), ('disk_write_bps', 0.0, 1e8),
             ('disk_busy_percent', 0.0, 60.0), ('gpu_percent', 0.0, 100.0), ('vram_percent', 5.0, 95.0), ('gpu_temperature_c', 35.0, 85.0),
             ('gpu_power_w', 10.0, 200.0)) kr(kind, lo, hi) ON kr.kind = s.kind;

-- Partitions of the days in the gap (the hub functions refuse days outside [now - 31 days, now + 7 days]).
SELECT format('SELECT checks.ensure_day_partition(%L), metrics.ensure_day_partition(%L)', to_timestamp(e), to_timestamp(e)) AS stmt
FROM fleet_tmp.cfg c, generate_series(c.old_e, c.new_e - 1, 86400) e \gexec
SELECT format('SELECT checks.ensure_day_partition(%L), metrics.ensure_day_partition(%L)', to_timestamp(c.new_e - 1), to_timestamp(c.new_e - 1))
FROM fleet_tmp.cfg c \gexec

\echo == heartbeats and uptime_minute of the gap
CREATE TABLE fleet_tmp.beat AS
SELECT c.id, t.e, x.hv, x.hv % 1000 AS r, c.idx
FROM fleet_tmp.chk c CROSS JOIN fleet_tmp.cfg f
CROSS JOIN LATERAL generate_series((f.old_e - c.offset_s + c.interval_s - 1) / c.interval_s, (f.new_e - 1 - c.offset_s) / c.interval_s) k
CROSS JOIN LATERAL (SELECT k * c.interval_s + c.offset_s AS e) t
CROSS JOIN LATERAL (SELECT fleet_tmp.h(c.idx, t.e) AS hv) x;
INSERT INTO checks.heartbeats
SELECT id, to_timestamp(e), CASE WHEN r < 3 THEN 'down' WHEN r < 20 THEN 'degraded' ELSE 'up' END,
       CASE WHEN r < 3 THEN NULL WHEN r < 20 THEN 1000 + (hv / 1000 % 500)::int ELSE 5 + (hv / 1000 % 120)::int END,
       CASE WHEN r < 3 THEN 'connection timed out' END
FROM fleet_tmp.beat;
INSERT INTO checks.uptime_minute
SELECT id, to_timestamp(e / 60 * 60), (r >= 20)::int, (r < 3)::int, (r >= 3 AND r < 20)::int, 0, 0, (r >= 3)::int,
       CASE WHEN r < 3 THEN NULL WHEN r < 20 THEN 1000 + (hv / 1000 % 500) ELSE 5 + (hv / 1000 % 120) END
FROM fleet_tmp.beat
ON CONFLICT (check_id, bucket) DO NOTHING;
UPDATE checks.checks c SET last_beat_at = to_timestamp(l.e), next_due_at = to_timestamp(l.e + c.interval_seconds),
    status = CASE WHEN l.r < 3 THEN 'down' WHEN l.r < 20 THEN 'degraded' ELSE 'up' END, failures = CASE WHEN l.r < 3 THEN 3 ELSE 0 END
FROM (SELECT DISTINCT ON (id) id, e, r FROM fleet_tmp.beat ORDER BY id, e DESC) l WHERE l.id = c.id;

\echo == samples and metrics.minute of the gap
INSERT INTO metrics.samples
SELECT s.id, to_timestamp(t.e), fleet_tmp.val(s.lo, s.hi, s.kind, s.boot_e, s.idx, t.e)
FROM fleet_tmp.ser s CROSS JOIN fleet_tmp.cfg f
CROSS JOIN LATERAL generate_series((f.old_e + s.interval_s - 1) / s.interval_s, (f.new_e - 1) / s.interval_s) k
CROSS JOIN LATERAL (SELECT k * s.interval_s AS e) t;
INSERT INTO metrics.minute
SELECT s.id, to_timestamp(t.e), a.avg,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg - 30 ELSE greatest(s.lo, a.avg - (s.hi - s.lo) * 0.03) END,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg + 30 ELSE least(s.hi, a.avg + (s.hi - s.lo) * 0.03) END,
       greatest(60 / s.interval_s, 1)
FROM fleet_tmp.ser s CROSS JOIN fleet_tmp.cfg f
CROSS JOIN LATERAL generate_series((f.old_e + 59) / 60, (f.new_e - 1) / 60) k
CROSS JOIN LATERAL (SELECT k * 60 AS e) t
CROSS JOIN LATERAL (SELECT fleet_tmp.val(s.lo, s.hi, s.kind, s.boot_e, s.idx, t.e) AS avg) a
ON CONFLICT (series_id, bucket) DO NOTHING;
UPDATE metrics.daemons SET last_batch_at = to_timestamp((SELECT new_e FROM fleet_tmp.cfg) - abs(hashtext(device_id::text)) % 10), stale_at = NULL;

DROP SCHEMA fleet_tmp CASCADE;
SELECT format('COMMENT ON TABLE devices.sites IS %L', 'anima-fleet anchor=' || :'new_anchor') AS stmt \gexec
ANALYZE checks.checks, checks.heartbeats, checks.uptime_minute, metrics.samples, metrics.minute, metrics.daemons;
