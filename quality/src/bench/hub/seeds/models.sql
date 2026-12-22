-- Models of a heavy user: a library of 50 models with 4 variants each, and 20 machines from the middle of the fleet that hold 10 copies
-- each, gave 100 model reports (the newest with 10 found models) and answered 200 requests each in the last two weeks.
CREATE TEMP TABLE machine AS
SELECT d.id, row_number() OVER (ORDER BY d.name) - 1 AS n FROM devices.devices d JOIN metrics.hardware h ON h.device_id = d.id
WHERE d.name >= 'device-00502' ORDER BY d.name LIMIT 20;
CREATE TEMP TABLE kind AS
SELECT v, (ARRAY['q4', 'q5', 'q8', 'mlx4'])[v] AS tag, (ARRAY['gguf', 'gguf', 'gguf', 'mlx'])[v] AS format,
       (ARRAY['Q4_K_M', 'Q5_K_M', 'Q8_0', '4bit'])[v] AS quantisation, (ARRAY[2, 3, 4, 2])[v] AS files FROM generate_series(1, 4) v;

INSERT INTO compute.models (id, name, family, parameter_count, context_length, layers, hidden_size, attention_heads, key_value_heads, capabilities, licence, publisher, added_at)
SELECT md5('bench-model-' || m)::uuid, 'bench-model-' || lpad(m::text, 2, '0'), 'family-' || m % 8, (1 + m % 9) * 1000000000::bigint, 131072, 32, 4096, 32, 8,
       ARRAY['chat', 'tools', 'coding'], 'apache-2.0', 'publisher-' || m % 8, now() - m * interval '4 days' FROM generate_series(1, 50) m;
INSERT INTO compute.aliases (alias, model_id) SELECT 'bench-alias-' || m, md5('bench-model-' || m)::uuid FROM generate_series(1, 50) m;
INSERT INTO compute.variants (model_id, tag, format, quantisation, repository, revision, id)
SELECT md5('bench-model-' || m)::uuid, k.tag, k.format, k.quantisation, 'unsloth/bench-model-' || m || '-' || k.tag, md5(m || k.tag) || '00000000',
       md5('bench-variant-' || m || '-' || k.v)::uuid FROM generate_series(1, 50) m CROSS JOIN kind k;
INSERT INTO compute.variant_files (model_id, tag, path, size_bytes, sha256)
SELECT md5('bench-model-' || m)::uuid, k.tag, 'model-' || f || CASE k.format WHEN 'gguf' THEN '.gguf' ELSE '.safetensors' END,
       (1 + m % 9) * 150000000::bigint * (1 + k.v % 4), md5(m || k.tag || f) || md5(f || k.tag || m)
FROM generate_series(1, 50) m CROSS JOIN kind k CROSS JOIN LATERAL generate_series(1, k.files) f;

-- One pull for each copy (one of 20 failed) and 100 reports of each machine, as rows of jobs.jobs that have ended.
CREATE TEMP TABLE held AS
SELECT x.id AS device, x.n * 10 + c AS i, 1 + (x.n * 7 + c * 3) % 50 AS m, 1 + (x.n + c) % 4 AS v FROM machine x CROSS JOIN generate_series(1, 10) c;
CREATE TEMP TABLE report AS
SELECT x.id AS device, x.n, r, now() - r * interval '3 hours' - interval '1 minute' AS at FROM machine x CROSS JOIN generate_series(0, 99) r;
INSERT INTO jobs.jobs (id, work_type, kind, parameters, limit_seconds, limit_idle_seconds, limit_memory_bytes, limit_disk_bytes, limit_orphan_seconds,
    state, attempt, last_device_id, machine_id, actor, claimed_at, reason, result, created_at, state_changed_at, ended_at)
SELECT w.id, w.work_type, 'model', w.parameters, 86400, 3600, 1073741824, 1, 600, w.state, 1, w.device, w.device, 'User', w.at, w.reason,
       jsonb_build_object('outcome', w.state, 'cause', w.reason, 'seconds', 30, 'model', w.model,
           'cleanup', '{"isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none"}'::jsonb), w.at, w.at, w.at
FROM (
    SELECT md5('bench-pull-' || h.i)::uuid AS id, 'model_pull' AS work_type, h.device, now() - h.i * interval '5 hours' AS at,
           CASE WHEN h.i % 20 = 7 THEN 'failed' ELSE 'done' END AS state, CASE WHEN h.i % 20 = 7 THEN 'network' END AS reason,
           jsonb_build_object('copy', md5('bench-copy-' || h.i)::uuid, 'gated', false) AS parameters,
           jsonb_build_object('copy', md5('bench-copy-' || h.i)::uuid, 'copyState', CASE WHEN h.i % 20 = 7 THEN 'failed' ELSE 'downloaded' END, 'bytes', 900000000, 'files', 2) AS model
    FROM held h
    UNION ALL
    SELECT md5('bench-report-' || r.n || '-' || r.r)::uuid, 'model_report', r.device, r.at, 'done', NULL, '{}'::jsonb,
           jsonb_build_object('at', to_char(r.at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
               'bandwidth', jsonb_build_object('measuredAt', extract(epoch FROM r.at)::bigint, 'memoryBytesPerSecond', 51539607552),
               'found', (SELECT jsonb_agg(jsonb_build_object('found', md5(r.n || '-' || f) || md5(f || '-' || r.n), 'tool', 'ollama', 'name', 'found-model-' || f || ':latest',
                             'format', 'gguf', 'files', 1, 'bytes', 4000000000, 'usable', true)) FROM generate_series(1, 10) f),
               'servers', jsonb_build_array(jsonb_build_object('server', md5('bench-server-' || r.n)::uuid, 'models', jsonb_build_array(jsonb_build_object(
                   'copy', md5('bench-copy-' || r.n * 10 + 1)::uuid, 'state', 'ready', 'reservedBytes', 2000000000, 'idleSeconds', 900, 'pinned', false, 'usedSecondsAgo', 120)))))
    FROM report r
) w;
INSERT INTO compute.copies (id, device_id, variant_id, model, tag, format, quantisation, repository, revision, size_bytes, files, pull_job_id, created_at)
SELECT md5('bench-copy-' || h.i)::uuid, h.device, md5('bench-variant-' || h.m || '-' || h.v)::uuid, 'bench-model-' || lpad(h.m::text, 2, '0'), k.tag, k.format,
       k.quantisation, 'unsloth/bench-model-' || h.m || '-' || k.tag, md5(h.m || k.tag) || '00000000', (1 + h.m % 9) * 150000000::bigint * (1 + h.v % 4) * k.files,
       k.files, md5('bench-pull-' || h.i)::uuid, now() - h.i * interval '5 hours'
FROM held h JOIN kind k ON k.v = h.v;
INSERT INTO compute.server_runtimes (device_id, server_id, runtime, version, backend, read_at)
SELECT id, md5('bench-server-' || n)::uuid, 'llama_server', 'b7000', 'cpu', now() FROM machine;

INSERT INTO compute.model_address_uses (id, computer_id, started_at, duration_ms, first_byte_ms, endpoint, model, resolved_model, tag, copy_id, node_id,
    choice, waited_ms, input_tokens, output_tokens, outcome, local_decode_ms, dispatch)
SELECT md5('bench-use-' || x.n || '-' || u)::uuid, x.id, now() - u * interval '95 minutes', 20000, 400, 'chat_completions', c.model, c.model, c.tag, c.id, x.id,
       'named', 0, 900, 300, 'done', 15000 + u * 10, jsonb_build_object('engine', 'llama_server', 'backend', 'cpu', 'release', 'b7000', 'context', 8192, 'localLayers', 32)
FROM machine x CROSS JOIN generate_series(1, 200) u JOIN compute.copies c ON c.id = md5('bench-copy-' || x.n * 10 + 1 + u % 10)::uuid;

VACUUM (ANALYZE) jobs.jobs, compute.models, compute.aliases, compute.variants, compute.variant_files, compute.copies, compute.server_runtimes, compute.model_address_uses;
