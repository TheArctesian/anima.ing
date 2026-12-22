-- Three agent threads of 20,000 entries of about 1 KB on device-00502: one works, one waits with an open question, and one waits for a
-- permission, which is not a question. In each, every 500th entry is a question that the next entry closes. Also one session of that
-- computer, whose content only the computer holds.
CREATE TEMPORARY TABLE long_threads AS
SELECT md5('bench-long-' || name)::uuid AS id, name, state FROM (VALUES ('working', 'working'), ('question', 'needs_you'), ('permission', 'needs_you')) t(name, state);

INSERT INTO agent_threads.summaries (id, device_id, runner_id, program, state, title, started_at, activity_at, repository, revision, first_published_at)
SELECT t.id, d.id, md5('bench-long-runner-' || t.name)::uuid, 'claude_code', t.state, 'Long thread: ' || t.name, now() - interval '20 days',
       now() - interval '1 minute', 'github.com/bench/repository-1', 1, now() - interval '20 days'
FROM long_threads t CROSS JOIN (SELECT id FROM devices.devices WHERE name = 'device-00502') d;

INSERT INTO agent_threads.entries (thread_id, sequence, content)
SELECT t.id, n, CASE
    WHEN n % 500 = 0 AND n < 20000 OR n = 20000 AND t.name <> 'working' THEN
        jsonb_build_object('change', 'asked', 'request', md5(t.name || '-request-' || n)::uuid, 'detail', jsonb_build_object(
            'id', 'toolu_' || n, 'kind', x.kind, 'tool', CASE x.kind WHEN 'question' THEN 'AskUserQuestion' ELSE 'Bash' END,
            'subject', CASE x.kind WHEN 'question' THEN 'Which index do you want?' ELSE 'cargo test' END, 'diff', NULL, 'session_rules', '[]'::jsonb,
            'questions', CASE x.kind WHEN 'question' THEN jsonb_build_array(jsonb_build_object('key', 'q1', 'header', NULL, 'text', 'Which index do you want?',
                'choices', jsonb_build_array('A partial index', 'A full index', 'None'), 'many', false)) ELSE '[]'::jsonb END))
    WHEN n % 500 = 1 AND n > 1 THEN jsonb_build_object('change', 'closed', 'request', md5(t.name || '-request-' || n - 1)::uuid)
    ELSE jsonb_build_object('change', 'said', 'event', jsonb_build_object('kind', CASE WHEN n % 3 = 0 THEN 'message' ELSE 'tool' END, 'text', x.text)) END
FROM long_threads t CROSS JOIN generate_series(1, 20000) n CROSS JOIN LATERAL (
    SELECT CASE WHEN n = 20000 AND t.name = 'permission' THEN 'command' ELSE 'question' END AS kind,
           (SELECT string_agg(md5(t.name || n || '-' || k), ' ') FROM generate_series(1, 28) k) AS text) x;

INSERT INTO agent_threads.session_lists (device_id, revision) SELECT id, 1 FROM devices.devices WHERE name = 'device-00502';
INSERT INTO agent_threads.session_references (id, device_id, program, session_id, repository, title, started_at, activity_at)
SELECT md5('bench-session-reference')::uuid, id, 'claude_code', 'bench-session', 'github.com/bench/repository-1', 'A past session', now() - interval '3 days', now() - interval '2 days'
FROM devices.devices WHERE name = 'device-00502';

VACUUM (ANALYZE) agent_threads.summaries, agent_threads.entries, agent_threads.session_references;
