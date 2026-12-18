-- A5e. Use only explicit owner inserts in this disposable database.
INSERT INTO private_builds.consumed
    (tenant,project,forge_instance,repository,commit_sha,recipe_revision,target,
     decision,handle,reviewer,authority,epoch)
VALUES
    (gen_random_uuid(),'00000000-0000-0000-0000-000000000010','github.com','123',
     repeat('ab',20),gen_random_uuid(),'linux-x86_64',
     '00000000-0000-0000-0000-000000000006','00000000-0000-0000-0000-000000000007',
     gen_random_uuid(),gen_random_uuid(),gen_random_uuid());
INSERT INTO private_builds.settled SELECT decision,'done',1 FROM private_builds.consumed;
INSERT INTO private_builds.results SELECT decision,'done',1 FROM private_builds.consumed;
INSERT INTO private_builds.standing(decision,reviewer,authority,epoch,attempt,valid_until)
SELECT decision,reviewer,authority,epoch,1,now()+interval '1 hour' FROM private_builds.consumed;
INSERT INTO private_builds.continuity(tenant,epoch,reader_version)
SELECT tenant,epoch,1 FROM private_builds.consumed;

-- Creation as owner must undo 0001's broad default privileges.
DO $$
DECLARE rel regclass;
BEGIN
    IF has_schema_privilege('anima_runtime','private_builds','CREATE,USAGE')
        OR has_function_privilege('anima_runtime','private_builds.summary(uuid,uuid)','EXECUTE')
    THEN RAISE EXCEPTION 'runtime gained automatic access'; END IF;
    FOR rel IN SELECT oid FROM pg_class WHERE relnamespace='private_builds'::regnamespace AND relkind='r'
    LOOP
        IF has_table_privilege('anima_runtime',rel,'SELECT,INSERT,UPDATE,DELETE,TRUNCATE,REFERENCES,TRIGGER')
            OR has_any_column_privilege('anima_runtime',rel,'SELECT,INSERT,UPDATE,REFERENCES')
        THEN RAISE EXCEPTION 'runtime can use %',rel; END IF;
    END LOOP;
END $$;
