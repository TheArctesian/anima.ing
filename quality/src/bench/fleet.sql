-- Synthetic fleet for the hub schema (worker R3, run "faster and smaller").
--
-- Usage (into a database that the hub migrations already filled, and that holds no fleet yet):
--   psql -v ON_ERROR_STOP=1 -v devices=1000 -v checks_per_device=10 -v raw_days=30 \
--        -v skew_device_factor=1 -f fleet.sql <database>
--
-- Variables (all optional except that a missing one takes the default shown):
--   devices             1000   devices (and as many rows in each per-device table)
--   checks_per_device   10     checks of each device (the first 9 of each 10 are probes, the 10th is a group)
--   skew_device_factor  1      device 1 gets checks_per_device * factor checks (100 = the skewed fleet)
--   raw_days            30     days of raw heartbeats (DB-009: 30)
--   sample_raw_days     =raw_days  days of raw metric samples (one partition per day)
--   dense_days          =raw_days  the newest days of raw heartbeats that hold every beat; each older day
--                       (up to raw_days) keeps only every thin_every-th beat, so the partition count and the
--                       index probes of "latest heartbeat of a check" stay those of DB-009, with fewer rows
--   sample_dense_days   =sample_raw_days  the same for raw samples
--   thin_every          60     the thinning step of the older days
--   minute_days         7      days of minute aggregates (DB-009: 7)
--   hour_days           90     days of hour aggregates (DB-009: 90)
--   day_days            730    days of day aggregates (DB-009: 2 years); also the age of the devices
--   sites               20     sites (devices are spread over them)
--   anchor              start of the current UTC minute; "now" of the data, text 'YYYY-MM-DD HH24:MI:SS+00'
--   vacuum              1      run VACUUM (ANALYZE) on the filled tables at the end
--
-- The data is deterministic: every value comes from hashint8 of the row number and the time, never from
-- random(). Two runs with the same variables (and the same anchor) give the same rows.
-- Run it as the role that ran the migrations, so that the default privileges of migration 0001 reach the
-- partitions it creates. The script makes the day partitions itself (the hub function
-- ensure_day_partition refuses days outside [now - 31 days, now + 7 days]; it would refuse nothing here,
-- but one INSERT per partition with the index built after the load is much faster).

\set ON_ERROR_STOP on
\timing on

\if :{?devices} \else \set devices 1000 \endif
\if :{?checks_per_device} \else \set checks_per_device 10 \endif
\if :{?skew_device_factor} \else \set skew_device_factor 1 \endif
\if :{?raw_days} \else \set raw_days 30 \endif
\if :{?sample_raw_days} \else \set sample_raw_days :raw_days \endif
\if :{?dense_days} \else \set dense_days :raw_days \endif
\if :{?sample_dense_days} \else \set sample_dense_days :sample_raw_days \endif
\if :{?thin_every} \else \set thin_every 60 \endif
\if :{?minute_days} \else \set minute_days 7 \endif
\if :{?hour_days} \else \set hour_days 90 \endif
\if :{?day_days} \else \set day_days 730 \endif
\if :{?sites} \else \set sites 20 \endif
\if :{?vacuum} \else \set vacuum 1 \endif
\if :{?anchor} \else
SELECT to_char(date_trunc('minute', now()) AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS"+00"') AS anchor \gset
\endif

SET synchronous_commit = off;
SET maintenance_work_mem = '1GB';
SET work_mem = '256MB';
SET max_parallel_maintenance_workers = 4;

\echo == plan: :devices devices, :checks_per_device checks each (skew factor :skew_device_factor), anchor :anchor
\echo == windows (days): heartbeats :raw_days (dense :dense_days), samples :sample_raw_days (dense :sample_dense_days), minute :minute_days, hour :hour_days, day :day_days, thin 1 in :thin_every

DROP SCHEMA IF EXISTS fleet_tmp CASCADE;
CREATE SCHEMA fleet_tmp;

CREATE TABLE fleet_tmp.cfg AS SELECT
    extract(epoch FROM :'anchor'::timestamptz)::bigint AS anchor_e,
    :devices::int AS devices, :checks_per_device::int AS cpd, :skew_device_factor::int AS skew,
    :raw_days::int AS raw_days, :sample_raw_days::int AS sample_days, :minute_days::int AS minute_days,
    :hour_days::int AS hour_days, :day_days::int AS day_days, least(:sites, :devices)::int AS sites,
    :dense_days::int AS dense_days, :sample_dense_days::int AS sample_dense_days, :thin_every::int AS thin;

-- A stable pseudo-random number in [0, 1000000) from two integers.
CREATE FUNCTION fleet_tmp.h(a bigint, b bigint) RETURNS bigint
LANGUAGE sql IMMUTABLE PARALLEL SAFE
AS $$ SELECT abs(hashint8(a * 1000003 + b)::bigint) % 1000000 $$;

-- The value of a metric series at second `e`: inside [lo, hi] by hash, or the uptime for uptime_seconds.
CREATE FUNCTION fleet_tmp.val(lo float8, hi float8, kind text, boot_e bigint, idx bigint, e bigint) RETURNS float8
LANGUAGE sql IMMUTABLE PARALLEL SAFE
AS $$ SELECT CASE WHEN kind = 'uptime_seconds' THEN (e - boot_e)::float8
                  ELSE lo + (hi - lo) * fleet_tmp.h(idx, e) / 1000000.0 END $$;

-- ---------------------------------------------------------------------------------------------
\echo == sites and devices
-- ---------------------------------------------------------------------------------------------
INSERT INTO devices.sites (id, name, subnet)
SELECT md5('site' || s)::uuid, 'site-' || lpad(s::text, 3, '0'), ('10.' || s || '.0.0/16')::cidr
FROM fleet_tmp.cfg c, generate_series(1, c.sites) s;

INSERT INTO devices.devices (id, site_id, name, host, ip, kind, os, created_at, updated_at, mac_address,
                             metrics_source, distribution, threshold_source_generation)
SELECT md5('device' || d)::uuid,
       md5('site' || ((d - 1) % c.sites + 1))::uuid,
       'device-' || lpad(d::text, 5, '0'),
       'device-' || lpad(d::text, 5, '0') || '.fleet.test',
       ('10.' || ((d - 1) % c.sites + 1) || '.' || ((d - 1) / c.sites / 250) || '.' || ((d - 1) / c.sites % 250 + 1))::inet,
       (ARRAY['server', 'nas', 'router', 'desktop'])[d % 4 + 1],
       CASE WHEN d % 10 < 6 THEN 'linux' WHEN d % 10 < 8 THEN 'macos' WHEN d % 10 = 8 THEN 'windows' ELSE 'other' END,
       to_timestamp(c.anchor_e - (c.day_days + 30) * 86400),
       to_timestamp(c.anchor_e - 3600),
       ('02:00:00:' || lpad(to_hex(d / 65536 % 256), 2, '0') || ':' || lpad(to_hex(d / 256 % 256), 2, '0') || ':'
           || lpad(to_hex(d % 256), 2, '0'))::macaddr,
       CASE WHEN d % 20 = 0 THEN 'none' WHEN d % 20 = 1 THEN 'ssh' ELSE 'daemon' END,
       CASE WHEN d % 10 < 6 THEN 'ubuntu' END,
       md5('generation' || d)::uuid
FROM fleet_tmp.cfg c, generate_series(1, c.devices) d;   -- the AFTER INSERT trigger adds rdp_ and vnc_settings

INSERT INTO devices.device_tags (device_id, tag)
SELECT md5('device' || d)::uuid, t
FROM fleet_tmp.cfg c, generate_series(1, c.devices) d,
     LATERAL (VALUES ('fleet'), ('site-' || lpad(((d - 1) % c.sites + 1)::text, 3, '0'))) v(t)
UNION ALL
SELECT md5('device' || d)::uuid, 'production' FROM fleet_tmp.cfg c, generate_series(1, c.devices) d WHERE d % 3 = 0;

INSERT INTO devices.ssh_settings (device_id, enabled, port, username, auth, configured)
SELECT md5('device' || d)::uuid, true, 22, 'anima', 'private_key', true
FROM fleet_tmp.cfg c, generate_series(1, c.devices) d WHERE d % 20 <> 0;

INSERT INTO metrics.daemons (device_id, token_sha256, expires_at, last_batch_at, daemon_version, threshold_enrollment_generation)
SELECT md5('device' || d)::uuid, sha256(convert_to('daemon-token-' || d, 'UTF8')),
       to_timestamp(c.anchor_e + 30 * 86400), to_timestamp(c.anchor_e - d % 10), '0.8.26', md5('enrolment' || d)::uuid
FROM fleet_tmp.cfg c, generate_series(1, c.devices) d WHERE d % 20 NOT IN (0, 1);

INSERT INTO metrics.drives (device_id, name, kind, size_bytes, mounts, found_at)
SELECT md5('device' || d)::uuid, 'nvme0n1', 'nvme', 500000000000 + (d % 8) * 250000000000, ARRAY['/'], to_timestamp(c.anchor_e - 86400)
FROM fleet_tmp.cfg c, generate_series(1, c.devices) d WHERE d % 20 <> 0;

INSERT INTO metrics.hardware (device_id, system_memory_bytes, usable_memory_bytes, usable_memory_source, free_disk_bytes,
                              cpu_features, backend_names, backend_reasons, power_source, thermal_state, operator_active, found_at)
SELECT md5('device' || d)::uuid, 8589934592 * (1 + d % 8), 6442450944 * (1 + d % 8), 'default_share', 100000000000 + d * 1000000,
       ARRAY['avx2', 'fma'], ARRAY['cpu'], ARRAY['available'], 'mains', 'nominal', false, to_timestamp(c.anchor_e - 86400)
FROM fleet_tmp.cfg c, generate_series(1, c.devices) d WHERE d % 20 NOT IN (0, 1);

INSERT INTO metrics.gpus (device_id, index, name, vendor, has_vram, found_at)
SELECT md5('device' || d)::uuid, 0, 'NVIDIA GeForce RTX 4070', 'nvidia', true, to_timestamp(c.anchor_e - 86400)
FROM fleet_tmp.cfg c, generate_series(1, c.devices) d WHERE d % 20 NOT IN (0, 1) AND d % 10 = 3;

-- ---------------------------------------------------------------------------------------------
\echo == checks
-- ---------------------------------------------------------------------------------------------
-- The plan: one row per check. Template by j mod 10: icmp, tcp 22, tcp 443, http, http, tls, dns, push, systemd, group.
CREATE TABLE fleet_tmp.chk AS
SELECT row_number() OVER (ORDER BY d, j) AS idx, d AS device_idx, j,
       md5('check' || d || '-' || j)::uuid AS id,
       t.type, t.interval_s,
       fleet_tmp.h(d, j) % t.interval_s AS offset_s
FROM fleet_tmp.cfg c
CROSS JOIN LATERAL generate_series(1, c.devices) d
CROSS JOIN LATERAL generate_series(0, CASE WHEN d = 1 THEN c.cpd * c.skew ELSE c.cpd END - 1) j
CROSS JOIN LATERAL (VALUES
    (0, 'icmp', 60), (1, 'tcp', 60), (2, 'tcp', 60), (3, 'http', 60), (4, 'http', 60),
    (5, 'tls', 3600), (6, 'dns', 300), (7, 'push', 300), (8, 'systemd', 60), (9, 'group', 60)
) t(slot, type, interval_s)
WHERE t.slot = j % 10;
ALTER TABLE fleet_tmp.chk ADD PRIMARY KEY (idx);

INSERT INTO checks.checks (id, device_id, parent_id, parent_type, type, name, interval_seconds, config, created_at, updated_at,
                           status, failures, next_due_at, last_beat_at, push_token)
SELECT k.id, md5('device' || k.device_idx)::uuid,
       CASE WHEN k.j % 10 IN (2, 3, 4) AND (k.j / 10) * 10 + 9 < dc.n THEN md5('check' || k.device_idx || '-' || ((k.j / 10) * 10 + 9))::uuid END,
       CASE WHEN k.j % 10 IN (2, 3, 4) AND (k.j / 10) * 10 + 9 < dc.n THEN 'group' END,
       k.type, k.type || '-' || lpad(k.j::text, 4, '0'), k.interval_s,
       -- The store keeps the settings without their type: it adds `type` from the column (checks/store/rows.rs config_of).
       (CASE k.type
           WHEN 'icmp' THEN '{"type": "icmp"}'::jsonb
           WHEN 'tcp' THEN jsonb_build_object('type', 'tcp', 'port', CASE k.j % 10 WHEN 1 THEN 22 ELSE 443 END)
           WHEN 'tls' THEN '{"type": "tls"}'::jsonb
           WHEN 'http' THEN jsonb_build_object('type', 'http', 'url', 'https://device-' || lpad(k.device_idx::text, 5, '0') || '.fleet.test/health')
           WHEN 'dns' THEN jsonb_build_object('type', 'dns', 'name', 'device-' || lpad(k.device_idx::text, 5, '0') || '.fleet.test')
           WHEN 'push' THEN '{"type": "push"}'::jsonb
           WHEN 'systemd' THEN '{"type": "systemd", "unit": "ssh.service"}'::jsonb
           ELSE '{"type": "group"}'::jsonb END) - 'type',
       to_timestamp(c.anchor_e - (c.day_days + 30) * 86400), to_timestamp(c.anchor_e - 3600),
       CASE WHEN k.type = 'group' THEN 'up' WHEN lb.r < 3 THEN 'down' WHEN lb.r < 20 THEN 'degraded' ELSE 'up' END,
       CASE WHEN k.type <> 'group' AND lb.r < 3 THEN 3 ELSE 0 END,
       to_timestamp(lb.e + k.interval_s),
       CASE WHEN k.type <> 'group' THEN to_timestamp(lb.e) END,
       CASE WHEN k.type = 'push' THEN 'anima_push_' || md5('push' || k.id) END
FROM fleet_tmp.chk k
CROSS JOIN fleet_tmp.cfg c
CROSS JOIN LATERAL (SELECT CASE WHEN k.device_idx = 1 THEN c.cpd * c.skew ELSE c.cpd END AS n) dc
CROSS JOIN LATERAL (SELECT ((c.anchor_e - 1 - k.offset_s) / k.interval_s) * k.interval_s + k.offset_s AS e) lb0
CROSS JOIN LATERAL (SELECT lb0.e AS e, fleet_tmp.h(k.idx, lb0.e) % 1000 AS r) lb;

-- ---------------------------------------------------------------------------------------------
\echo == metric series
-- ---------------------------------------------------------------------------------------------
CREATE TABLE fleet_tmp.ser AS
SELECT row_number() OVER (ORDER BY d, n) AS idx, d AS device_idx,
       md5('series' || d || '-' || kd.kind || '-' || kd.label)::uuid AS id,
       kd.kind, kd.label, kd.gpu_index, kd.lo, kd.hi,
       CASE WHEN d % 20 = 1 THEN 30 ELSE 10 END AS interval_s,       -- ssh collector 30 s (MET-001), daemon 10 s (MET-015)
       c.anchor_e - 20 * 86400 - d AS boot_e
FROM fleet_tmp.cfg c
CROSS JOIN LATERAL generate_series(1, c.devices) d
CROSS JOIN LATERAL (VALUES
    (1, 'cpu_percent', '', NULL::int, 2.0, 90.0), (2, 'memory_percent', '', NULL, 20.0, 85.0),
    (3, 'memory_bytes', '', NULL, 2e9, 16e9), (4, 'disk_percent', '/', NULL, 40.0, 70.0),
    (5, 'disk_bytes', '/', NULL, 1e11, 5e11), (6, 'network_in_bps', 'eth0', NULL, 0.0, 5e7),
    (7, 'network_out_bps', 'eth0', NULL, 0.0, 2e7), (8, 'uptime_seconds', '', NULL, 0.0, 0.0),
    (9, 'load_1', '', NULL, 0.0, 4.0), (10, 'load_5', '', NULL, 0.0, 3.0), (11, 'load_15', '', NULL, 0.0, 2.0),
    (12, 'disk_read_bps', 'nvme0n1', NULL, 0.0, 1e8), (13, 'disk_write_bps', 'nvme0n1', NULL, 0.0, 1e8),
    (14, 'disk_busy_percent', 'nvme0n1', NULL, 0.0, 60.0),
    (15, 'gpu_percent', '0', 0, 0.0, 100.0), (16, 'vram_percent', '0', 0, 5.0, 95.0),
    (17, 'gpu_temperature_c', '0', 0, 35.0, 85.0), (18, 'gpu_power_w', '0', 0, 10.0, 200.0)
) kd(n, kind, label, gpu_index, lo, hi)
WHERE d % 20 <> 0 AND (kd.n <= 14 OR d % 10 = 3);
ALTER TABLE fleet_tmp.ser ADD PRIMARY KEY (idx);

INSERT INTO metrics.series (id, device_id, kind, label, gpu_index, created_at)
SELECT s.id, md5('device' || s.device_idx)::uuid, s.kind, s.label, s.gpu_index, to_timestamp(c.anchor_e - (c.day_days + 30) * 86400)
FROM fleet_tmp.ser s, fleet_tmp.cfg c;

-- ---------------------------------------------------------------------------------------------
\echo == raw heartbeats (one table for each UTC day, index built after the load, then attached)
-- ---------------------------------------------------------------------------------------------
SELECT format($f$CREATE TABLE checks.heartbeats_%1$s (LIKE checks.heartbeats INCLUDING DEFAULTS INCLUDING CONSTRAINTS)$f$, p.sfx) AS stmt
FROM (SELECT to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD') AS sfx
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.raw_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0) p
\gexec

-- For each day: load, then bounds + primary key, then attach (no validation scan, no index build under the parent lock).
SELECT format($f$
INSERT INTO checks.heartbeats_%1$s
SELECT c.id, to_timestamp(t.e),
       CASE WHEN r.r < 3 THEN 'down' WHEN r.r < 20 THEN 'degraded' ELSE 'up' END,
       CASE WHEN r.r < 3 THEN NULL WHEN r.r < 20 THEN 1000 + (r.hv / 1000 %% 500)::int
            ELSE 5 + (r.hv / 1000 %% 120)::int END,
       CASE WHEN r.r < 3 THEN 'connection timed out' END
FROM fleet_tmp.chk c
CROSS JOIN LATERAL generate_series(((%4$s - c.offset_s + c.interval_s - 1) / c.interval_s + %6$s - 1) / %6$s * %6$s,
                                   (%5$s - 1 - c.offset_s) / c.interval_s, %6$s) AS k
CROSS JOIN LATERAL (SELECT k * c.interval_s + c.offset_s AS e) t
CROSS JOIN LATERAL (SELECT hv, hv %% 1000 AS r FROM (SELECT fleet_tmp.h(c.idx, t.e) AS hv) q) r
WHERE c.type <> 'group'$f$, p.sfx, p.d_lo, p.d_hi, p.lo_e, p.hi_e, p.step) AS stmt
FROM (SELECT to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD') AS sfx,
             to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_lo,
             to_char(to_timestamp(d0 + 86400) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_hi,
             greatest(d0, c.anchor_e - c.raw_days * 86400) AS lo_e, least(d0 + 86400, c.anchor_e) AS hi_e,
             CASE WHEN least(d0 + 86400, c.anchor_e) <= c.anchor_e - c.dense_days * 86400 THEN c.thin ELSE 1 END AS step
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.raw_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

SELECT format($f$ALTER TABLE checks.heartbeats_%1$s ADD CONSTRAINT bounds CHECK (at >= %2$L AND at < %3$L), ADD PRIMARY KEY (check_id, at)$f$, p.sfx, p.d_lo, p.d_hi) AS stmt
FROM (SELECT to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD') AS sfx,
             to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_lo,
             to_char(to_timestamp(d0 + 86400) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_hi
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.raw_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

SELECT format($f$ALTER TABLE checks.heartbeats ATTACH PARTITION checks.heartbeats_%1$s FOR VALUES FROM (%2$L) TO (%3$L)$f$, p.sfx, p.d_lo, p.d_hi) AS stmt
FROM (SELECT to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD') AS sfx,
             to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_lo,
             to_char(to_timestamp(d0 + 86400) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_hi
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.raw_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

SELECT format($f$ALTER TABLE checks.heartbeats_%1$s DROP CONSTRAINT bounds$f$, to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD')) AS stmt
FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.raw_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
\gexec

-- ---------------------------------------------------------------------------------------------
\echo == raw metric samples
-- ---------------------------------------------------------------------------------------------
SELECT format($f$CREATE TABLE metrics.samples_%1$s (LIKE metrics.samples INCLUDING DEFAULTS INCLUDING CONSTRAINTS)$f$,
              to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD')) AS stmt
FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.sample_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
\gexec

SELECT format($f$
INSERT INTO metrics.samples_%1$s
SELECT s.id, to_timestamp(t.e), fleet_tmp.val(s.lo, s.hi, s.kind, s.boot_e, s.idx, t.e)
FROM fleet_tmp.ser s
CROSS JOIN LATERAL generate_series(((%4$s + s.interval_s - 1) / s.interval_s + %6$s - 1) / %6$s * %6$s,
                                   (%5$s - 1) / s.interval_s, %6$s) AS k
CROSS JOIN LATERAL (SELECT k * s.interval_s AS e) t$f$, p.sfx, p.d_lo, p.d_hi, p.lo_e, p.hi_e, p.step) AS stmt
FROM (SELECT to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD') AS sfx,
             to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_lo,
             to_char(to_timestamp(d0 + 86400) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_hi,
             greatest(d0, c.anchor_e - c.sample_days * 86400) AS lo_e, least(d0 + 86400, c.anchor_e) AS hi_e,
             CASE WHEN least(d0 + 86400, c.anchor_e) <= c.anchor_e - c.sample_dense_days * 86400 THEN c.thin ELSE 1 END AS step
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.sample_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

SELECT format($f$ALTER TABLE metrics.samples_%1$s ADD CONSTRAINT bounds CHECK (at >= %2$L AND at < %3$L), ADD PRIMARY KEY (series_id, at)$f$, p.sfx, p.d_lo, p.d_hi) AS stmt
FROM (SELECT to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD') AS sfx,
             to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_lo,
             to_char(to_timestamp(d0 + 86400) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_hi
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.sample_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

SELECT format($f$ALTER TABLE metrics.samples ATTACH PARTITION metrics.samples_%1$s FOR VALUES FROM (%2$L) TO (%3$L)$f$, p.sfx, p.d_lo, p.d_hi) AS stmt
FROM (SELECT to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD') AS sfx,
             to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_lo,
             to_char(to_timestamp(d0 + 86400) AT TIME ZONE 'UTC', 'YYYY-MM-DD') || ' 00:00:00+00' AS d_hi
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.sample_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

SELECT format($f$ALTER TABLE metrics.samples_%1$s DROP CONSTRAINT bounds$f$, to_char(to_timestamp(d0) AT TIME ZONE 'UTC', 'YYYYMMDD')) AS stmt
FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.sample_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
\gexec

-- ---------------------------------------------------------------------------------------------
\echo == aggregates: drop primary and foreign keys, load, restore them with the names of the migrations
-- ---------------------------------------------------------------------------------------------
ALTER TABLE checks.uptime_minute DROP CONSTRAINT uptime_minute_pkey, DROP CONSTRAINT uptime_minute_check_id_fkey;
ALTER TABLE checks.uptime_hour   DROP CONSTRAINT uptime_hour_pkey,   DROP CONSTRAINT uptime_hour_check_id_fkey;
ALTER TABLE checks.uptime_day    DROP CONSTRAINT uptime_day_pkey,    DROP CONSTRAINT uptime_day_check_id_fkey;
ALTER TABLE metrics.minute DROP CONSTRAINT minute_pkey, DROP CONSTRAINT minute_series_id_fkey;
ALTER TABLE metrics.hour   DROP CONSTRAINT hour_pkey,   DROP CONSTRAINT hour_series_id_fkey;
ALTER TABLE metrics.day    DROP CONSTRAINT day_pkey,    DROP CONSTRAINT day_series_id_fkey;

\echo == checks.uptime_minute (one row for each beat of the last minute_days)
SELECT format($f$
INSERT INTO checks.uptime_minute
SELECT c.id, to_timestamp(t.e / 60 * 60),
       (r.r >= 20)::int, (r.r < 3)::int, (r.r >= 3 AND r.r < 20)::int, 0, 0, (r.r >= 3)::int,
       CASE WHEN r.r < 3 THEN NULL WHEN r.r < 20 THEN 1000 + (r.hv / 1000 %% 500)
            ELSE 5 + (r.hv / 1000 %% 120) END
FROM fleet_tmp.chk c
CROSS JOIN LATERAL generate_series((%1$s - c.offset_s + c.interval_s - 1) / c.interval_s, (%2$s - 1 - c.offset_s) / c.interval_s) AS k
CROSS JOIN LATERAL (SELECT k * c.interval_s + c.offset_s AS e) t
CROSS JOIN LATERAL (SELECT hv, hv %% 1000 AS r FROM (SELECT fleet_tmp.h(c.idx, t.e) AS hv) q) r
WHERE c.type <> 'group'$f$, p.lo_e, p.hi_e) AS stmt
FROM (SELECT greatest(d0, c.anchor_e - c.minute_days * 86400) AS lo_e, least(d0 + 86400, c.anchor_e) AS hi_e
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.minute_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

\echo == checks.uptime_hour (one row for each check and hour of the last hour_days)
SELECT format($f$
INSERT INTO checks.uptime_hour
SELECT c.id, to_timestamp(t.e), n.n - dn.dn - dg.dg, dn.dn, dg.dg, 0, 0, n.n - dn.dn,
       CASE WHEN n.n - dn.dn > 0 THEN 5 + (fleet_tmp.h(c.idx + 7, t.e) %% 120) END
FROM fleet_tmp.chk c
CROSS JOIN LATERAL generate_series((%1$s + 3599) / 3600, (%2$s - 1) / 3600) AS k
CROSS JOIN LATERAL (SELECT k * 3600 AS e) t
CROSS JOIN LATERAL (SELECT greatest(3600 / c.interval_s, 1) AS n) n
CROSS JOIN LATERAL (SELECT CASE WHEN fleet_tmp.h(c.idx, t.e) %% 1000 < 30 THEN least(n.n, 1 + fleet_tmp.h(c.idx + 3, t.e) %% 3) ELSE 0 END AS dn) dn
CROSS JOIN LATERAL (SELECT CASE WHEN fleet_tmp.h(c.idx + 1, t.e) %% 1000 < 170 THEN least(n.n - dn.dn, 1 + fleet_tmp.h(c.idx + 5, t.e) %% 3) ELSE 0 END AS dg) dg
WHERE c.type <> 'group'$f$, p.lo_e, p.hi_e) AS stmt
FROM (SELECT greatest(d0, (c.anchor_e - c.hour_days * 86400) / 3600 * 3600) AS lo_e, least(d0 + 86400, c.anchor_e) AS hi_e
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.hour_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

\echo == checks.uptime_day (one row for each check and day of the last day_days)
INSERT INTO checks.uptime_day
SELECT c.id, to_timestamp(t.e), n.n - dn.dn - dg.dg, dn.dn, dg.dg, 0, 0, n.n - dn.dn, 5 + (fleet_tmp.h(c.idx + 7, t.e) % 120)
FROM fleet_tmp.chk c
CROSS JOIN fleet_tmp.cfg f
CROSS JOIN LATERAL generate_series((f.anchor_e - f.day_days * 86400 + 86399) / 86400, (f.anchor_e - 1) / 86400) AS k
CROSS JOIN LATERAL (SELECT k * 86400 AS e) t
CROSS JOIN LATERAL (SELECT 86400 / c.interval_s AS n) n
CROSS JOIN LATERAL (SELECT least(n.n, fleet_tmp.h(c.idx, t.e) % (n.n / 50 + 1)) AS dn) dn
CROSS JOIN LATERAL (SELECT least(n.n - dn.dn, fleet_tmp.h(c.idx + 1, t.e) % (n.n / 20 + 1)) AS dg) dg
WHERE c.type <> 'group';

\echo == metrics.minute
SELECT format($f$
INSERT INTO metrics.minute
SELECT s.id, to_timestamp(t.e), a.avg,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg - 30 ELSE greatest(s.lo, a.avg - (s.hi - s.lo) * 0.03) END,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg + 30 ELSE least(s.hi, a.avg + (s.hi - s.lo) * 0.03) END,
       greatest(60 / s.interval_s, 1)
FROM fleet_tmp.ser s
CROSS JOIN LATERAL generate_series((%1$s + 59) / 60, (%2$s - 1) / 60) AS k
CROSS JOIN LATERAL (SELECT k * 60 AS e) t
CROSS JOIN LATERAL (SELECT fleet_tmp.val(s.lo, s.hi, s.kind, s.boot_e, s.idx, t.e) AS avg) a$f$, p.lo_e, p.hi_e) AS stmt
FROM (SELECT greatest(d0, c.anchor_e - c.minute_days * 86400) AS lo_e, least(d0 + 86400, c.anchor_e) AS hi_e
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.minute_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

\echo == metrics.hour
SELECT format($f$
INSERT INTO metrics.hour
SELECT s.id, to_timestamp(t.e), a.avg,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg - 1800 ELSE greatest(s.lo, a.avg - (s.hi - s.lo) * 0.1) END,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg + 1800 ELSE least(s.hi, a.avg + (s.hi - s.lo) * 0.1) END,
       3600 / s.interval_s
FROM fleet_tmp.ser s
CROSS JOIN LATERAL generate_series((%1$s + 3599) / 3600, (%2$s - 1) / 3600) AS k
CROSS JOIN LATERAL (SELECT k * 3600 AS e) t
CROSS JOIN LATERAL (SELECT fleet_tmp.val(s.lo, s.hi, s.kind, s.boot_e, s.idx, t.e) AS avg) a$f$, p.lo_e, p.hi_e) AS stmt
FROM (SELECT greatest(d0, (c.anchor_e - c.hour_days * 86400) / 3600 * 3600) AS lo_e, least(d0 + 86400, c.anchor_e) AS hi_e
      FROM fleet_tmp.cfg c, generate_series((c.anchor_e - c.hour_days * 86400) / 86400 * 86400, (c.anchor_e - 1) / 86400 * 86400, 86400) d0
      ORDER BY d0) p
\gexec

\echo == metrics.day
INSERT INTO metrics.day
SELECT s.id, to_timestamp(t.e), a.avg,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg - 43200 ELSE greatest(s.lo, a.avg - (s.hi - s.lo) * 0.25) END,
       CASE WHEN s.kind = 'uptime_seconds' THEN a.avg + 43200 ELSE least(s.hi, a.avg + (s.hi - s.lo) * 0.25) END,
       86400 / s.interval_s
FROM fleet_tmp.ser s
CROSS JOIN fleet_tmp.cfg f
CROSS JOIN LATERAL generate_series((f.anchor_e - f.day_days * 86400 + 86399) / 86400, (f.anchor_e - 1) / 86400) AS k
CROSS JOIN LATERAL (SELECT k * 86400 AS e) t
CROSS JOIN LATERAL (SELECT fleet_tmp.val(s.lo, s.hi, s.kind, s.boot_e, s.idx, t.e) AS avg) a;

\echo == restore keys of the aggregate tables
ALTER TABLE checks.uptime_minute ADD CONSTRAINT uptime_minute_pkey PRIMARY KEY (check_id, bucket);
ALTER TABLE checks.uptime_hour   ADD CONSTRAINT uptime_hour_pkey   PRIMARY KEY (check_id, bucket);
ALTER TABLE checks.uptime_day    ADD CONSTRAINT uptime_day_pkey    PRIMARY KEY (check_id, bucket);
ALTER TABLE metrics.minute ADD CONSTRAINT minute_pkey PRIMARY KEY (series_id, bucket);
ALTER TABLE metrics.hour   ADD CONSTRAINT hour_pkey   PRIMARY KEY (series_id, bucket);
ALTER TABLE metrics.day    ADD CONSTRAINT day_pkey    PRIMARY KEY (series_id, bucket);
ALTER TABLE checks.uptime_minute ADD CONSTRAINT uptime_minute_check_id_fkey FOREIGN KEY (check_id) REFERENCES checks.checks (id) ON DELETE CASCADE;
ALTER TABLE checks.uptime_hour   ADD CONSTRAINT uptime_hour_check_id_fkey   FOREIGN KEY (check_id) REFERENCES checks.checks (id) ON DELETE CASCADE;
ALTER TABLE checks.uptime_day    ADD CONSTRAINT uptime_day_check_id_fkey    FOREIGN KEY (check_id) REFERENCES checks.checks (id) ON DELETE CASCADE;
ALTER TABLE metrics.minute ADD CONSTRAINT minute_series_id_fkey FOREIGN KEY (series_id) REFERENCES metrics.series (id) ON DELETE CASCADE;
ALTER TABLE metrics.hour   ADD CONSTRAINT hour_series_id_fkey   FOREIGN KEY (series_id) REFERENCES metrics.series (id) ON DELETE CASCADE;
ALTER TABLE metrics.day    ADD CONSTRAINT day_series_id_fkey    FOREIGN KEY (series_id) REFERENCES metrics.series (id) ON DELETE CASCADE;

-- ---------------------------------------------------------------------------------------------
\echo == analyze, vacuum, volumes
-- ---------------------------------------------------------------------------------------------
DROP SCHEMA fleet_tmp CASCADE;
-- advance.sql reads the anchor from here (a comment is the only mark the script leaves outside the tables it fills).
SELECT format('COMMENT ON TABLE devices.sites IS %L', 'anima-fleet anchor=' || :'anchor') AS stmt \gexec
ANALYZE;
SELECT 'VACUUM (ANALYZE, PARALLEL 4) checks.checks, checks.heartbeats, checks.uptime_minute, checks.uptime_hour, checks.uptime_day, '
       || 'metrics.series, metrics.samples, metrics.minute, metrics.hour, metrics.day, devices.devices' AS stmt
WHERE :vacuum = 1
\gexec

\timing off
WITH t(tbl, rel) AS (VALUES
    ('devices.sites', 'devices.sites'), ('devices.devices', 'devices.devices'), ('devices.device_tags', 'devices.device_tags'),
    ('devices.ssh_settings', 'devices.ssh_settings'), ('metrics.daemons', 'metrics.daemons'), ('metrics.drives', 'metrics.drives'),
    ('metrics.hardware', 'metrics.hardware'), ('metrics.gpus', 'metrics.gpus'), ('checks.checks', 'checks.checks'),
    ('metrics.series', 'metrics.series'), ('checks.heartbeats', 'checks.heartbeats'), ('metrics.samples', 'metrics.samples'),
    ('checks.uptime_minute', 'checks.uptime_minute'), ('checks.uptime_hour', 'checks.uptime_hour'), ('checks.uptime_day', 'checks.uptime_day'),
    ('metrics.minute', 'metrics.minute'), ('metrics.hour', 'metrics.hour'), ('metrics.day', 'metrics.day'))
SELECT tbl,
       (xpath('/row/n/text()', query_to_xml(format('SELECT count(*) AS n FROM %s', rel), false, true, '')))[1]::text::bigint AS rows,
       b.bytes, pg_size_pretty(b.bytes) AS size,
       (SELECT count(*) FROM pg_partition_tree(rel::regclass) WHERE isleaf AND level > 0) AS partitions
FROM t
CROSS JOIN LATERAL (SELECT CASE WHEN c.relkind = 'p'
        THEN (SELECT sum(pg_total_relation_size(relid)) FROM pg_partition_tree(c.oid) WHERE isleaf)
        ELSE pg_total_relation_size(c.oid) END AS bytes
    FROM pg_class c WHERE c.oid = t.rel::regclass) b
ORDER BY b.bytes DESC;
SELECT pg_size_pretty(pg_database_size(current_database())) AS database_size;
