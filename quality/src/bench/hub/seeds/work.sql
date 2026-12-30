-- Work items of a heavy user: 10,000 ended builds over 90 days (nothing trims jobs.jobs) and the 24 that wait or run now,
-- each looked at by five machines. Deterministic but for the clock.
WITH machine AS (
    SELECT device_id AS id, row_number() OVER (ORDER BY device_id) - 1 AS n FROM metrics.daemons ORDER BY device_id LIMIT 5
), planned AS (
    SELECT i, CASE WHEN i > 24 THEN (ARRAY['done', 'done', 'done', 'failed', 'stopped'])[1 + i % 5] WHEN i > 12 THEN 'queued'
                   WHEN i > 4 THEN 'running' ELSE (ARRAY['claimed', 'preparing', 'finishing', 'finishing'])[i] END AS state,
           now() - CASE WHEN i > 24 THEN i * interval '776 seconds' ELSE i * interval '20 seconds' END AS made
    FROM generate_series(1, 10024) i
)
INSERT INTO jobs.jobs (id, work_type, kind, os, architecture, forge, owner, name, parameters, limit_seconds, limit_idle_seconds,
    limit_memory_bytes, limit_disk_bytes, limit_orphan_seconds, state, attempt, device_id, last_device_id, lease_ends_at, claimed_at,
    reason, created_at, state_changed_at, ended_at)
SELECT md5('bench-job-' || p.i)::uuid, 'build', 'container', 'linux', 'x86_64', 'github', 'bench', 'repository-' || p.i % 40,
       jsonb_build_object('recipe', 'oci_image', 'commit', md5(p.i::text) || '00000000', 'target', 'linux-x86_64', 'trigger', 'push', 'origin', 'hub'),
       3600, 600, 4294967296, 21474836480, 300, p.state, (p.state <> 'queued')::int,
       CASE WHEN p.state IN ('claimed', 'preparing', 'running', 'finishing') THEN m.id END, CASE WHEN p.state <> 'queued' THEN m.id END,
       CASE WHEN p.state IN ('claimed', 'preparing', 'running', 'finishing') THEN now() + interval '1 hour' END,
       CASE WHEN p.state <> 'queued' THEN p.made + interval '5 seconds' END, NULL,
       p.made, p.made + interval '5 seconds', CASE WHEN p.i > 24 THEN p.made + interval '6 minutes' END
FROM planned p JOIN machine m ON m.n = p.i % 5;

INSERT INTO jobs.decisions (job_id, device_id, machine, at, verdict, free_memory_bytes, free_disk_bytes)
SELECT j.id, d.device_id, 'machine-' || right(d.device_id::text, 4), j.created_at + interval '2 seconds',
       CASE WHEN d.device_id = j.last_device_id THEN 'fits' ELSE 'memory' END, 8589934592, 107374182400
FROM jobs.jobs j CROSS JOIN (SELECT device_id FROM metrics.daemons ORDER BY device_id LIMIT 5) d;

ANALYZE jobs.jobs, jobs.decisions;
