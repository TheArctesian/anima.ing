-- Agent threads of a heavy user: 5,000 threads of a year on five computers and 12 repositories. The newest 500 keep 60 entries each
-- of about 1 KB, or `rows`, and 40 of them wait for the person with an open question, which is the last entry.
\if :{?rows} \else \set rows 60 \endif
WITH computer AS (
    SELECT d.id, row_number() OVER (ORDER BY d.name) - 1 AS n
    FROM devices.devices d JOIN metrics.daemons m ON m.device_id = d.id WHERE d.name >= 'device-00502' ORDER BY d.name LIMIT 5
)
INSERT INTO agent_threads.summaries (id, device_id, runner_id, program, state, title, started_at, activity_at, repository, revision, first_published_at)
SELECT md5('bench-thread-' || i)::uuid, c.id, md5('bench-runner-' || i)::uuid, CASE WHEN i % 3 = 0 THEN 'codex' ELSE 'claude_code' END,
       CASE WHEN i <= 500 AND i % 25 IN (1, 7) THEN 'needs_you' WHEN i <= 10 THEN 'working' WHEN i % 4 = 0 THEN 'stopped' ELSE 'idle' END,
       'Thread ' || i || ': make the list of the devices faster and add its test', now() - i * interval '105 minutes' - interval '1 hour',
       now() - i * interval '105 minutes', 'bench/repository-' || i % 12, 60, now() - i * interval '105 minutes'
FROM generate_series(1, 5000) i JOIN computer c ON c.n = i % 5;

INSERT INTO agent_threads.entries (thread_id, sequence, content)
SELECT s.id, n, CASE WHEN n = :rows AND s.state = 'needs_you' THEN
           jsonb_build_object('change', 'asked', 'request', md5('bench-request-' || i)::uuid, 'detail', jsonb_build_object(
               'id', 'toolu_' || i, 'kind', 'question', 'tool', 'AskUserQuestion', 'subject', 'Which index do you want?', 'diff', NULL, 'session_rules', '[]'::jsonb,
               'questions', jsonb_build_array(jsonb_build_object('key', 'q1', 'header', NULL, 'text', 'Which index do you want?',
                   'choices', jsonb_build_array('A partial index', 'A full index', 'None'), 'many', false))))
       ELSE jsonb_build_object('change', 'said', 'event', jsonb_build_object('kind', CASE WHEN n % 3 = 0 THEN 'message' ELSE 'tool' END, 'text', x.text)) END
FROM generate_series(1, 500) i JOIN agent_threads.summaries s ON s.id = md5('bench-thread-' || i)::uuid CROSS JOIN generate_series(1, :rows) n
CROSS JOIN LATERAL (SELECT string_agg(md5(i || '-' || n || '-' || k), ' ') AS text FROM generate_series(1, 28) k) x;

VACUUM (ANALYZE) agent_threads.summaries, agent_threads.entries;
