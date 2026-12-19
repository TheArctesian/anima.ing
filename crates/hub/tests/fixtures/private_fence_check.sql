-- A5f (OD-W63). Model of the candidate fence check, run by the database owner on the old
-- database before the backup is taken. One row for each refusal. No rows
-- means that no session of a non-owner role is open and that no role but the
-- owner holds CONNECT or TEMPORARY. A superuser or a member of the owner role
-- can still connect without CONNECT: G1 stops such programs, and the restore
-- check refuses such a login among the readers that reopening admits. Owner
-- sessions are the operator's own and are accounted for separately.
WITH db AS (
    SELECT oid, datdba AS owner, coalesce(datacl, acldefault('d', datdba)) AS acl
    FROM pg_database WHERE datname = current_database()
)
SELECT 'reader_connect' AS code,
    CASE a.grantee WHEN 0 THEN 'PUBLIC' ELSE a.grantee::regrole::text END AS object
FROM db, aclexplode(db.acl) a
WHERE a.grantee <> db.owner AND a.privilege_type IN ('CONNECT', 'TEMPORARY')
UNION ALL SELECT 'open_session', s.usename FROM pg_stat_activity s, db
    WHERE s.datid = db.oid AND s.pid <> pg_backend_pid()
        AND s.backend_type = 'client backend' AND s.usesysid <> db.owner
UNION ALL SELECT 'prepared_transaction', p.gid FROM pg_prepared_xacts p
    WHERE p.database = current_database()
UNION ALL SELECT 'replication_slot', r.slot_name FROM pg_replication_slots r
    WHERE r.database = current_database() OR r.slot_type = 'physical'
UNION ALL SELECT 'standby', r.application_name FROM pg_stat_replication r
ORDER BY 1, 2
