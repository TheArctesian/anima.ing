-- The audit log of a heavy user: 200,000 entries, or `rows`, over the last 360 days (the hub keeps a year) in the day partitions that the hub
-- makes, and their whole hash chain. Four of ten entries belong to a job, as created, started, a key fetched and ended.
\if :{?rows} \else \set rows 200000 \endif
SELECT events.ensure_day_partition('audit_log', day) FROM generate_series(now() - interval '360 days', now(), interval '1 day') day;

CREATE TEMP TABLE planned AS
SELECT i, md5('bench-audit-' || i)::uuid AS id, now() - (:rows + 1 - i) * (interval '31100000 seconds' / :rows) AS at, o.id AS operator_id, o.username AS operator_name,
       CASE WHEN i % 10 < 4 THEN (ARRAY['create', 'start', 'fetch', 'end'])[1 + i % 10] ELSE 'update' END AS action,
       CASE WHEN i % 10 < 4 THEN 'job' ELSE 'check' END AS target_type,
       md5('bench-target-' || CASE WHEN i % 10 < 4 THEN i / 10 ELSE i % 9000 END)::uuid::text AS target_id,
       -- The members are in the order of RFC 8785 and without spaces, because the hash of a link covers this text.
       CASE i % 10 WHEN 0 THEN format('{"kind":"container","project":null,"repository":"bench/repository-%s","secrets":[],"type":"build"}', i % 40)
                   WHEN 1 THEN '{"asked":{"architecture":"x86_64","diskBytes":21474836480,"kind":"container","type":"build"},"attempt":1}'
                   WHEN 2 THEN '{"attempt":1,"purpose":"clone"}' WHEN 3 THEN '{"attempt":1,"state":"done"}'
                   ELSE format('{"intervalSeconds":%s,"name":"probe-%s"}', 30 + i % 90, i % 9) END AS change,
       CASE WHEN i % 10 IN (1, 2) THEN 'hub' ELSE 'user' END AS actor_kind, CASE WHEN i % 10 IN (1, 2) THEN NULL ELSE 'browser' END AS token_kind
FROM generate_series(1, :rows) i CROSS JOIN (SELECT id, username FROM access.operators LIMIT 1) o;

INSERT INTO events.audit_log (id, at, operator_id, operator_name, action, target_type, target_id, client_addr, change, actor_kind, token_kind)
SELECT id, at, operator_id, operator_name, action, target_type, target_id, '192.0.2.10', change::jsonb, actor_kind, token_kind FROM planned;

-- Each link hashes the one before it, so the rows go one by one; `anima audit verify` proves that the text is the hub's (LOG-022).
DO $$
DECLARE
    entry record;
    previous bytea := decode(repeat('00', 32), 'hex');
    link bytea;
BEGIN
    TRUNCATE events.audit_chain;
    FOR entry IN SELECT * FROM planned ORDER BY i LOOP
        link := sha256(convert_to(format(
            '{"action":%s,"actorKind":%s,"apiKeyName":null,"at":"%s","change":%s,"clientAddr":"192.0.2.10","id":"%s","operatorId":"%s","operatorName":%s,"previous":"%s","seq":%s,"targetId":"%s","targetType":"%s","tokenKind":%s}',
            to_json(entry.action), to_json(entry.actor_kind), to_char(entry.at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"'), entry.change,
            entry.id, entry.operator_id, to_json(entry.operator_name), encode(previous, 'hex'), entry.i, entry.target_id, entry.target_type,
            coalesce(to_json(entry.token_kind)::text, 'null')), 'UTF8'));
        INSERT INTO events.audit_chain (seq, entry_id, entry_at, previous, hash) VALUES (entry.i, entry.id, entry.at, previous, link);
        previous := link;
    END LOOP;
END;
$$;

VACUUM (ANALYZE) events.audit_log, events.audit_chain;
