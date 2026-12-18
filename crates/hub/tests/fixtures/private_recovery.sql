-- A5e. Only the test owner can provide synthetic independent evidence.
DO $$
DECLARE d private_builds.consumed; change text;
BEGIN
    SELECT * INTO STRICT d FROM private_builds.consumed;
    IF EXISTS (SELECT FROM private_builds.summary(d.reviewer,d.handle))
    THEN RAISE EXCEPTION 'read enabled by default'; END IF;
    UPDATE private_builds.continuity SET held=false,older_readers_fenced=true;
    IF EXISTS (SELECT FROM private_builds.summary(d.reviewer,d.handle))
    THEN RAISE EXCEPTION 'missing eligibility'; END IF;
    UPDATE private_builds.standing SET eligible=true;
    IF NOT EXISTS (SELECT FROM private_builds.summary(d.reviewer,d.handle) s
                   WHERE to_jsonb(s)=jsonb_build_object('state','done','attempt',1))
    THEN RAISE EXCEPTION 'missing exact summary'; END IF;
    IF EXISTS (SELECT FROM private_builds.summary(gen_random_uuid(),d.handle))
        OR EXISTS (SELECT FROM private_builds.summary(d.reviewer,d.decision))
    THEN RAISE EXCEPTION 'caller or handle substitution'; END IF;

    FOREACH change IN ARRAY ARRAY[
        'UPDATE private_builds.continuity SET held=true',
        'UPDATE private_builds.continuity SET older_readers_fenced=false',
        'UPDATE private_builds.continuity SET epoch=gen_random_uuid()',
        'UPDATE private_builds.continuity SET tenant=gen_random_uuid()',
        'UPDATE private_builds.continuity SET reader_version=2',
        'DELETE FROM private_builds.continuity',
        'UPDATE private_builds.standing SET authority=gen_random_uuid()',
        'UPDATE private_builds.standing SET epoch=gen_random_uuid()',
        'UPDATE private_builds.standing SET reviewer=gen_random_uuid()',
        'UPDATE private_builds.standing SET valid_until=clock_timestamp()',
        'DELETE FROM private_builds.standing',
        'UPDATE private_builds.results SET attempt=2',
        'UPDATE private_builds.results SET state=''failed''',
        'WITH bumped AS (UPDATE private_builds.results SET attempt=2 RETURNING decision)
            UPDATE private_builds.standing SET attempt=2 WHERE decision IN (SELECT decision FROM bumped)',
        'DELETE FROM private_builds.results'
    ] LOOP
        BEGIN
            EXECUTE change;
            IF EXISTS (SELECT FROM private_builds.summary(d.reviewer,d.handle))
            THEN RAISE EXCEPTION 'disclosed after %',change; END IF;
            RAISE SQLSTATE 'A5001';
        EXCEPTION WHEN SQLSTATE 'A5001' THEN NULL;
        END;
    END LOOP;

    BEGIN
        INSERT INTO private_builds.consumed
        SELECT d.tenant,d.project,d.forge_instance,'9007199254740993',d.commit_sha,d.recipe_revision,
               d.target,gen_random_uuid(),gen_random_uuid(),d.reviewer,d.authority,d.epoch;
        RAISE EXCEPTION 'out-of-range GitHub identifier';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    INSERT INTO private_builds.retired VALUES(d.decision);
    DELETE FROM private_builds.results;
    INSERT INTO private_builds.results VALUES(d.decision,'done',1);
    IF EXISTS (SELECT FROM private_builds.summary(d.reviewer,d.handle))
    THEN RAISE EXCEPTION 'reintroduced result revived a retired receipt'; END IF;
    DELETE FROM private_builds.results;
    DELETE FROM private_builds.standing;
    BEGIN
        DELETE FROM private_builds.consumed;
        RAISE EXCEPTION 'deletion bypassed retirement';
    EXCEPTION WHEN foreign_key_violation OR insufficient_privilege THEN NULL;
    END;
    BEGIN
        INSERT INTO private_builds.consumed
        SELECT d.tenant,d.project,d.forge_instance,d.repository,d.commit_sha,d.recipe_revision,
               d.target,gen_random_uuid(),gen_random_uuid(),gen_random_uuid(),gen_random_uuid(),gen_random_uuid();
        RAISE EXCEPTION 'replacement authority reopened a consumed decision';
    EXCEPTION WHEN unique_violation THEN NULL;
    END;
END $$;
