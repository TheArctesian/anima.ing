-- The session history of a heavy user: 20,000 ended sessions over the last year, one in ten to device-00502, half of them SSH.
-- The hub ends each live session when it starts, so none is live. RDP and VNC sessions have the numbers of their quality.
WITH machine AS (
    SELECT id, name, row_number() OVER (ORDER BY name) - 1 AS n, count(*) OVER () AS total FROM devices.devices
), planned AS (
    SELECT i, now() - i * interval '26 minutes' AS started_at, (ARRAY['ssh', 'rdp', 'ssh', 'vnc'])[1 + i % 4] AS protocol,
           CASE WHEN i % 10 = 0 THEN 501 ELSE abs(hashtext('session-' || i)::bigint) END AS pick
    FROM generate_series(1, 20000) i
)
INSERT INTO sessions.sessions (id, device_id, device_name, protocol, operator_id, operator_name, client_addr, started_at, ended_at, end_reason,
                               quality_reports, mean_hub_round_trip_ms, mean_gateway_round_trip_ms, mean_processing_lag_ms,
                               mean_frames_per_second, mean_dropped_frames_per_second, mean_bytes_per_second)
SELECT md5('bench-session-' || p.i)::uuid, m.id, m.name, p.protocol, o.id, o.username, '192.0.2.10', p.started_at,
       p.started_at + (1 + p.i % 25) * interval '1 minute', (ARRAY['operator', 'remote_closed', 'timeout'])[1 + p.i % 3],
       q.reports, q.reports * 0.5, q.reports * 0.25, q.reports * 0.1, 30, 0.5, 250000
FROM planned p JOIN machine m ON m.n = p.pick % m.total CROSS JOIN (SELECT id, username FROM access.operators LIMIT 1) o
     CROSS JOIN LATERAL (SELECT CASE WHEN p.protocol <> 'ssh' THEN 10 + p.i % 50 END AS reports) q;

VACUUM (ANALYZE) sessions.sessions;
