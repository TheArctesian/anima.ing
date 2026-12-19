-- A5f (OD-W63). Model of the candidate restore check for the private store, run by the
-- database owner on the restored database before each reopening step. One
-- row for each refusal. No rows means that the store remains closed to every
-- non-owner role. $1 names the logins that reopening admits through
-- anima_runtime. Production checks every member, because one cluster serves
-- one installation (K2). The shared test cluster holds other tests' roles.
-- $2 is the epoch of the old database: a store that still has it was not
-- replaced (G6), also when the archive was taken while the store was held.
-- The continuity row is read only when its table exists, so a missing store
-- is a refusal and not an error. An empty store has nothing to hold.
WITH db AS (
    SELECT datdba AS owner, coalesce(datacl, acldefault('d', datdba)) AS acl
    FROM pg_database WHERE datname = current_database()
), store AS (
    SELECT oid, nspowner, coalesce(nspacl, acldefault('n', nspowner)) AS acl
    FROM pg_namespace WHERE nspname = 'private_builds'
), expected(relname) AS (
    VALUES ('continuity'), ('consumed'), ('standing'), ('settled'), ('results'), ('retired')
), rel AS (
    SELECT c.oid, c.relname, c.relkind, c.relowner, c.relrowsecurity,
        coalesce(c.relacl, acldefault('r', c.relowner)) AS acl
    FROM pg_class c JOIN store s ON c.relnamespace = s.oid
    WHERE c.relkind <> 'i'
), fn AS (
    SELECT p.oid, p.proname, p.proowner, p.prosecdef, p.proconfig,
        coalesce(p.proacl, acldefault('f', p.proowner)) AS acl
    FROM pg_proc p JOIN store s ON p.pronamespace = s.oid
), granted AS (
    SELECT 'schema private_builds' AS object, a.* FROM store, aclexplode(store.acl) a
    UNION ALL SELECT 'table ' || relname, a.* FROM rel, aclexplode(rel.acl) a
    UNION ALL SELECT 'column ' || r.relname || '.' || t.attname, a.*
        FROM rel r JOIN pg_attribute t ON t.attrelid = r.oid, aclexplode(t.attacl) a
        WHERE t.attacl IS NOT NULL
    UNION ALL SELECT 'function ' || proname, a.* FROM fn, aclexplode(fn.acl) a
), continuity AS (
    SELECT CASE WHEN relname = 'continuity' THEN query_to_xml(format(
        'SELECT count(*) > 1 AS many,
            coalesce(bool_or(NOT held OR older_readers_fenced), false) AS open,
            coalesce(bool_or(epoch = %L), false) AS old
        FROM private_builds.continuity', $2::uuid), false, true, '') END AS x
    FROM rel WHERE relname = 'continuity' AND relkind = 'r'
), readers AS (
    SELECT r.* FROM pg_roles r WHERE r.rolname = 'anima_runtime' OR r.rolname = ANY ($1::text[])
), refusals(code, object) AS (
    SELECT 'missing_store', 'schema private_builds' WHERE NOT EXISTS (SELECT FROM store)
    UNION ALL SELECT 'missing_table', e.relname FROM expected e
        WHERE NOT EXISTS (SELECT FROM rel WHERE rel.relname = e.relname AND rel.relkind = 'r')
    UNION ALL SELECT 'unexpected_object', relname FROM rel
        WHERE relkind <> 'r' OR relname NOT IN (SELECT relname FROM expected)
    UNION ALL SELECT 'unexpected_object', proname FROM fn WHERE proname <> 'summary'
    UNION ALL SELECT 'unexpected_object', t.tgname FROM pg_trigger t JOIN rel ON t.tgrelid = rel.oid
        WHERE NOT t.tgisinternal
    UNION ALL SELECT 'unexpected_object', w.rulename FROM pg_rewrite w JOIN rel ON w.ev_class = rel.oid
    UNION ALL SELECT 'unexpected_object', evtname FROM pg_event_trigger
    UNION ALL SELECT 'policy_present', p.polname FROM pg_policy p JOIN rel ON p.polrelid = rel.oid
    UNION ALL SELECT 'foreign_owner', 'schema private_builds' FROM store, db WHERE nspowner <> owner
    UNION ALL SELECT 'foreign_owner', relname FROM rel, db WHERE relowner <> owner
    UNION ALL SELECT 'foreign_owner', proname FROM fn, db WHERE proowner <> owner
    UNION ALL SELECT 'row_security_off', relname FROM rel WHERE relkind = 'r' AND NOT relrowsecurity
    UNION ALL SELECT 'non_owner_privilege',
            object || ' ' || privilege_type || ' '
            || CASE grantee WHEN 0 THEN 'PUBLIC' ELSE grantee::regrole::text END
        FROM granted, db WHERE grantee <> owner
    UNION ALL SELECT 'owner_can_rewrite', object || ' ' || privilege_type FROM granted, db
        WHERE grantee = owner AND (
            (object IN ('table consumed', 'table settled', 'table retired')
                AND privilege_type IN ('UPDATE', 'DELETE', 'TRUNCATE'))
            OR (object LIKE 'column %' AND object <> 'column consumed.fk_lock'))
    UNION ALL SELECT 'default_privilege', defaclobjtype::text FROM pg_default_acl d JOIN store s
        ON d.defaclnamespace = s.oid
    UNION ALL SELECT 'unsafe_function', proname FROM fn WHERE prosecdef
        OR NOT coalesce(proconfig @> ARRAY['search_path=pg_catalog, pg_temp'], false)
    UNION ALL SELECT 'continuity_not_held', 'continuity' FROM continuity
        WHERE (xpath('/row/many/text()', x))[1]::text = 'true'
            OR (xpath('/row/open/text()', x))[1]::text = 'true'
    UNION ALL SELECT 'epoch_not_replaced', 'continuity' FROM continuity
        WHERE (xpath('/row/old/text()', x))[1]::text = 'true'
    UNION ALL SELECT 'public_connect', privilege_type FROM db, aclexplode(db.acl) a
        WHERE a.grantee = 0
    UNION ALL SELECT 'extra_connect', grantee::regrole::text FROM db, aclexplode(db.acl) a
        WHERE a.grantee NOT IN (0, db.owner, 'anima_runtime'::regrole)
    UNION ALL SELECT 'privileged_reader', rolname FROM readers, db WHERE rolsuper OR rolbypassrls
        OR rolreplication OR rolcreaterole OR pg_has_role(readers.oid, db.owner, 'MEMBER')
        OR EXISTS (SELECT FROM pg_roles p WHERE pg_has_role(readers.oid, p.oid, 'MEMBER')
            AND p.rolname IN ('pg_read_all_data', 'pg_write_all_data', 'pg_maintain',
                'pg_read_server_files', 'pg_write_server_files', 'pg_execute_server_program'))
)
SELECT code, object FROM refusals ORDER BY code, object
