-- The use of the agent programs in a year of a heavy user: 20,000 sessions, about 55 a day, on five computers and 12 repositories, each
-- over three UTC days. Each session has the main model of its program, and one in four a second, small one. Ten accounts with limits.
CREATE TEMPORARY TABLE computers AS
SELECT d.id, row_number() OVER (ORDER BY d.name) - 1 AS n
FROM devices.devices d JOIN metrics.daemons m ON m.device_id = d.id WHERE d.name >= 'device-00502' ORDER BY d.name LIMIT 5;

INSERT INTO agent_usage.states (device_id, state) SELECT id, 'reading' FROM computers;

INSERT INTO agent_usage.sessions (device_id, source, external_id, started_at, ended_at, repository, model)
SELECT c.id, p.source, 'bench-session-' || i, p.ended_at - interval '49 hours', p.ended_at, 'github.com/bench/repository-' || i % 12, p.model
FROM generate_series(1, 20000) i JOIN computers c ON c.n = i % 5 CROSS JOIN LATERAL (
    SELECT now() - i * interval '26 minutes' AS ended_at, CASE WHEN i % 3 = 0 THEN 'codex' ELSE 'claude_code' END AS source,
           CASE WHEN i % 3 = 0 THEN 'gpt-6-sol' ELSE 'claude-opus-5-5' END AS model) p;

INSERT INTO agent_usage.session_days (session_id, day, prompts, tool_calls)
SELECT s.id, (s.ended_at AT TIME ZONE 'UTC')::date - back, 5 + s.id % 20, 50 + s.id % 300 FROM agent_usage.sessions s CROSS JOIN generate_series(0, 2) back;

INSERT INTO agent_usage.day_models (session_id, day, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens)
SELECT d.session_id, d.day, m.model, 2000 + d.session_id % 9000, 20000 + d.session_id % 50000, 4000000 + d.session_id % 900000, 300000 + d.session_id % 90000
FROM agent_usage.session_days d JOIN agent_usage.sessions s ON s.id = d.session_id
CROSS JOIN LATERAL (SELECT s.model UNION ALL SELECT CASE s.source WHEN 'codex' THEN 'gpt-6-luna' ELSE 'claude-haiku-4-5' END WHERE s.id % 4 = 0) m(model);

INSERT INTO agent_usage.accounts (device_id, source, key, plan, reported_at)
SELECT c.id, s.source, encode(sha256(convert_to('bench-account-' || s.source || c.n % 2, 'UTF8')), 'hex'), 'max', now() - interval '1 minute'
FROM computers c CROSS JOIN (VALUES ('claude_code'), ('codex')) s(source);
INSERT INTO agent_usage.account_limits (device_id, source, key, window_name, used_percent, resets_at, reached)
SELECT a.device_id, a.source, a.key, w.name, w.used, now() + interval '3 hours', false
FROM agent_usage.accounts a CROSS JOIN (VALUES ('five_hour', 40), ('seven_day', 70)) w(name, used);

VACUUM (ANALYZE) agent_usage.sessions, agent_usage.session_days, agent_usage.day_models, agent_usage.accounts, agent_usage.account_limits, agent_usage.states;
