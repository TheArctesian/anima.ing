-- The Updates group with 1,000 devices: each daemon says that it can update, on four versions, with a paused rollout in four steps and
-- 20 kept releases; one daemon in five runs Anima OS and reported its updater.
WITH daemon AS (
    SELECT device_id AS id, row_number() OVER (ORDER BY device_id) AS n FROM metrics.daemons
)
INSERT INTO rollout.machines (device_id, batch_at, installed, anima_os, said, target, switch_on, previous, busy, last_version, last_result, last_cause, last_tries, held)
SELECT id, now(), '0.8.' || 26 - n % 4, n % 5 = 0, true, CASE WHEN n % 3 = 0 THEN 'darwin-universal' ELSE 'linux-x86_64' END, n % 40 > 0,
       '0.8.' || 25 - n % 4, false, CASE WHEN n % 10 = 1 THEN '0.8.26' END, CASE WHEN n % 10 = 1 THEN 'rolled_back' END,
       CASE WHEN n % 10 = 1 THEN 'start_failed' END, CASE WHEN n % 10 = 1 THEN 1 END, n % 50 = 0
FROM daemon ON CONFLICT (device_id) DO UPDATE SET batch_at = excluded.batch_at, installed = excluded.installed;

INSERT INTO rollout.releases (target, version, replaces_from, restore_needed, size, checked_at)
SELECT t, '0.8.' || v, '0.8.0', false, 40000000, now() FROM generate_series(17, 26) v CROSS JOIN unnest(ARRAY['linux-x86_64', 'darwin-universal']) t;

INSERT INTO rollout.rollouts (id, version, started_at, actor_kind, paused_at)
VALUES (md5('bench-rollout')::uuid, '0.8.26', now() - interval '2 hours', 'user', now() - interval '1 hour');
INSERT INTO rollout.steps (rollout_id, position, machines, started_at, good_at)
SELECT md5('bench-rollout')::uuid, s.position, array_agg(s.device_id ORDER BY s.device_id), CASE WHEN s.position < 2 THEN now() - interval '2 hours' END,
       CASE WHEN s.position = 0 THEN now() - interval '90 minutes' END
FROM (SELECT device_id, CASE WHEN n = 1 THEN 0 WHEN n <= 90 THEN 1 WHEN n <= 400 THEN 2 ELSE 3 END AS position
      FROM (SELECT device_id, row_number() OVER (ORDER BY device_id) AS n FROM metrics.daemons) d) s
GROUP BY s.position;

INSERT INTO os_updates.reports (device_id, report, received_at, release)
SELECT m.device_id, jsonb_build_object('release', r.release, 'staged', '20261220033000', 'channel', 'stable', 'checkedAt', extract(epoch FROM now())::bigint,
           'boot', 'current', 'hubConfirmed', true, 'last', jsonb_build_object('version', r.release, 'result', 'current', 'at', extract(epoch FROM now())::bigint - 86400),
           'unattended', jsonb_build_object('enabled', true, 'window', jsonb_build_object('start', '03:30', 'minutes', 120), 'waitingOn', jsonb_build_array('job', 'container'))),
       now(), r.release
FROM rollout.machines m CROSS JOIN LATERAL (SELECT CASE WHEN m.installed = '0.8.26' THEN '20261217033000' ELSE '20261203033000' END AS release) r WHERE m.anima_os;

VACUUM (ANALYZE) rollout.machines, rollout.releases, rollout.rollouts, rollout.steps, os_updates.reports;
