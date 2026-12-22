-- Releases of a heavy user: 50 releases with a job for each of the 3 targets and 3 builders. Job 1 has the longest log that the hub
-- keeps (2 MiB with 64 bytes for each line), the others 1,000 lines. Every job is ended, so the hub changes none.
INSERT INTO access.api_tokens (id, operator_id, token_hash, kind, scope, expires_at, created_at)
SELECT md5('bench-builder-token-' || i)::uuid, o.id, sha256(convert_to('bench-builder-' || i, 'UTF8')), 'login', 'write', now() + interval '1 year', now()
FROM generate_series(1, 3) i CROSS JOIN (SELECT id FROM access.operators ORDER BY id LIMIT 1) o;
INSERT INTO builds.builders (id, name, os, arch, client_addr, token_id, enrolled_at, last_seen_at)
SELECT md5('bench-builder-' || i)::uuid, 'builder-' || i, (ARRAY['linux', 'macos', 'windows'])[i], (ARRAY['x86_64', 'aarch64', 'x86_64'])[i],
       '192.0.2.1'::inet, md5('bench-builder-token-' || i)::uuid, now() - interval '1 year', now()
FROM generate_series(1, 3) i;

INSERT INTO builds.releases (id, version, commit_sha, created_by, created_by_name, created_at)
SELECT md5('bench-release-' || i)::uuid, '0.9.' || 50 - i, md5(i::text) || '00000000', o.id, 'bench', now() - i * interval '3 days'
FROM generate_series(1, 50) i CROSS JOIN (SELECT id FROM access.operators ORDER BY id LIMIT 1) o;
INSERT INTO builds.jobs (id, release_id, target, version, state, failure_reason, attempts, builder_id, builder_name, log_sequence, created_at,
    queued_at, claimed_at, building_at, uploading_at, published_at, failed_at, state_changed_at, feed_sent_at, objects_removed_at)
SELECT md5('bench-build-' || (i - 1) * 3 + t)::uuid, r.id, (ARRAY['linux-x86_64', 'darwin-universal', 'windows-x86_64'])[t], r.version,
       CASE WHEN failed THEN 'failed' ELSE 'published' END, CASE WHEN failed THEN 'The build program ended with exit code 101.' END, 1,
       md5('bench-builder-' || t)::uuid, 'builder-' || t, CASE WHEN i = 1 AND t = 1 THEN 12000 ELSE 1000 END, r.created_at, r.created_at,
       r.created_at + interval '5 seconds', r.created_at + interval '9 seconds', CASE WHEN NOT failed THEN r.created_at + interval '20 minutes' END,
       CASE WHEN NOT failed THEN r.created_at + interval '22 minutes' END, CASE WHEN failed THEN r.created_at + interval '12 minutes' END,
       r.created_at + interval '22 minutes', CASE WHEN NOT failed THEN r.created_at + interval '23 minutes' END, NULL
FROM generate_series(1, 50) i JOIN builds.releases r ON r.id = md5('bench-release-' || i)::uuid
CROSS JOIN generate_series(1, 3) t CROSS JOIN LATERAL (SELECT (i * 3 + t) % 11 = 0 AS failed) f;

INSERT INTO builds.log_lines (job_id, sequence, text)
SELECT md5('bench-build-' || j)::uuid, n, rpad('   Compiling package-' || n % 900 || ' v1.' || n % 40 || '.0 (/work/checkout/crates/package-' || n % 900 || ') ', 80 + n % 60, 'x')
FROM generate_series(1, 150) j CROSS JOIN LATERAL generate_series(1, CASE WHEN j = 1 THEN 12000 ELSE 1000 END) n;

VACUUM (ANALYZE) access.api_tokens, builds.builders, builds.releases, builds.jobs, builds.log_lines;
