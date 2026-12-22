-- Projects of a heavy user, switched on: 500 projects in 12 groups with 700 repositories of two accounts, 40 of the projects left
-- out, 2,100 signs, 700 resources and 70 previews of 60 KB. No account has a key or a sync that is due, so nothing asks GitHub.
INSERT INTO extensions.switches (key, is_on, changed_at, changed_by) VALUES ('projects', true, now(), 'bench')
ON CONFLICT (key) DO UPDATE SET is_on = true;

INSERT INTO sources.accounts (id, source, label, instance_key, last_sync_at, next_sync_at, created_at)
SELECT md5('bench-account-' || i)::uuid, 'github', 'bench-owner-' || i, 'bench-' || i, now(), now() + interval '10 years', now() - interval '1 year'
FROM generate_series(0, 1) i;

INSERT INTO projects.groups (id, name, created_at) SELECT md5('bench-group-' || i)::uuid, 'Group ' || i, now() FROM generate_series(0, 11) i;
INSERT INTO projects.projects (id, slug, name, created_at, group_id)
SELECT md5('bench-project-' || i)::uuid, 'bench-project-' || lpad(i::text, 4, '0'), 'bench-project-' || lpad(i::text, 4, '0'),
       now() - i * interval '1 day', CASE WHEN i % 3 > 0 THEN md5('bench-group-' || i % 12)::uuid END
FROM generate_series(1, 500) i;

-- Repositories 501 to 700 are the second ones of projects 1 to 200. `original` has the size of a record of GitHub, about 6 KB.
INSERT INTO projects.repositories (id, project_id, account_id, forge, external_id, full_name, html_url, default_branch, private, archived,
    fork, description, pushed_at, original, left_out_at, first_seen_at, updated_at, listed_at, repository_created_at, stars,
    primary_language, size_kib, last_commit_at, commit_count)
SELECT md5('bench-repository-' || i)::uuid, md5('bench-project-' || p)::uuid, md5('bench-account-' || i % 2)::uuid, 'github', i::text,
       'bench-owner-' || i % 2 || '/repository-' || i, 'https://github.example.test/bench-owner-' || i % 2 || '/repository-' || i, 'main',
       i % 3 = 0, i % 20 = 0, i % 10 = 0, 'The description of repository ' || i || ', about as long as people write them.', now() - i * interval '7 hours',
       (SELECT jsonb_object_agg('field_' || f, md5(i || '-' || f) || md5(f || '-' || i)) FROM generate_series(1, 75) f),
       CASE WHEN p > 460 THEN now() - interval '30 days' END, now() - i * interval '1 day', now(), now(), now() - i * interval '2 days', i % 90,
       (ARRAY['Rust', 'TypeScript', 'Go', 'Python', 'Swift', 'Kotlin', 'Svelte', 'Shell'])[1 + i % 8], i * 40, now() - i * interval '7 hours', i * 3
FROM generate_series(1, 700) i CROSS JOIN LATERAL (SELECT CASE WHEN i > 500 THEN i - 500 ELSE i END AS p) q;

INSERT INTO projects.signs (repository_id, origin, sign, path)
SELECT md5('bench-repository-' || i)::uuid, 'tree', s.sign, s.path
FROM generate_series(1, 700) i CROSS JOIN (VALUES ('dockerfile', 'Dockerfile'), ('compose_file', 'deploy/compose.yaml'), ('wrangler_config', 'wrangler.toml')) s (sign, path);
INSERT INTO projects.resources (id, project_id, kind, state, found_at, confirmed_at, confirmed_by)
SELECT md5('bench-resource-' || k.kind || i)::uuid, md5('bench-project-' || i)::uuid, k.kind, CASE WHEN i % 2 = 0 THEN 'confirmed' ELSE 'found' END,
       now() - interval '20 days', CASE WHEN i % 2 = 0 THEN now() END, CASE WHEN i % 2 = 0 THEN 'operator' END
FROM generate_series(1, 500) i CROSS JOIN (VALUES ('server', 1), ('cloudflare', 5)) k (kind, nth) WHERE k.nth = 1 OR i % 5 < 2;
INSERT INTO projects.repository_previews (repository_id, media_type, bytes, sha256, fetched_at)
SELECT md5('bench-repository-' || i * 10)::uuid, 'image/png', b.bytes, sha256(b.bytes), now()
FROM generate_series(1, 70) i CROSS JOIN LATERAL (SELECT decode(string_agg(md5(i || '-' || n), ''), 'hex') AS bytes FROM generate_series(1, 3750) n) b;

VACUUM (ANALYZE) sources.accounts, projects.groups, projects.projects, projects.repositories, projects.signs, projects.resources, projects.repository_previews;
