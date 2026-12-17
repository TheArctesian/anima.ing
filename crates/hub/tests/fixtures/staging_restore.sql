-- A subtransaction rolls back the tenant and its witness together. Local
-- variables retain the synthetic operator's observations outside that snapshot.
DO $$
DECLARE original uuid; second_id uuid; pending uuid; consumed uuid;
        attempt uuid:=gen_random_uuid(); browser uuid; confirmation uuid;
        previous_confirmation uuid; previous_browser uuid;
        previous_epoch uuid; old_epoch uuid; previous_session int; current_epoch uuid; who int;
        fresh uuid; op uuid;
BEGIN
    SELECT epoch INTO STRICT old_epoch FROM staging_lab.identity;
    original:=pg_temp.issue(1,pg_temp.review(1,1,10),gen_random_uuid(),11);
    second_id:=pg_temp.issue(1,pg_temp.review(1,2,10),gen_random_uuid(),11);
    pending:=pg_temp.review(1,1,12);
    BEGIN
        PERFORM pg_temp.check_that(pg_temp.inspect(1,second_id,12) AND pg_temp.inspect(1,original,12),
            'visible before fencing');
        consumed:=pg_temp.issue(1,pending,attempt,13);
        PERFORM pg_temp.check_that(pg_temp.inspect(1,consumed,14),'lost successor control');
        RAISE SQLSTATE 'A2001';
    EXCEPTION WHEN SQLSTATE 'A2001' THEN NULL;
    END;

    FOR cycle IN 1..2 LOOP
        BEGIN
            -- The administrator fences before any caller can see the restored rows.
            PERFORM pg_temp.check_that((SELECT state='ready' AND stamp=fingerprint
                FROM pg_temp.recovery,staging_lab.seal),'matching snapshot');
            browser:=gen_random_uuid();
            confirmation:=pg_temp.retire(browser,40);
            SELECT epoch,session_id INTO STRICT current_epoch,who FROM pg_temp.recovery;
            PERFORM pg_temp.check_that(confirmation IS NOT NULL AND old_epoch<>current_epoch AND
                current_epoch=(SELECT epoch FROM staging_lab.identity),'new binding');
            IF cycle=2 THEN
                PERFORM pg_temp.check_that(current_epoch<>previous_epoch AND who<>previous_session,
                    'repeated restore needs new identities');
                PERFORM pg_temp.check_that(NOT pg_temp.reopen(previous_browser,previous_confirmation,41),
                    'earlier confirmation');
                PERFORM pg_temp.check_that(NOT pg_temp.reopen(previous_browser,confirmation,41),
                    'earlier browser');
            END IF;
            PERFORM pg_temp.check_that(NOT pg_temp.reopen(gen_random_uuid(),confirmation,41),'other browser');
            PERFORM pg_temp.check_that(NOT pg_temp.reopen(browser,gen_random_uuid(),41),'other confirmation');
            PERFORM pg_temp.check_that(NOT pg_temp.reopen(browser,confirmation,340),'expired confirmation');
            PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,second_id,41),'tenant hold');
            PERFORM pg_temp.check_that(pg_temp.reopen(browser,confirmation,41),'exact reopening');
            PERFORM pg_temp.check_that(NOT pg_temp.reopen(browser,confirmation,41),'single use');
            PERFORM pg_temp.check_that(pg_temp.review(who,1,42) IS NULL,'no automatic entitlement');
            -- Independent fixture observations after reopening.
            PERFORM pg_temp.owner_event('confirm');
            PERFORM pg_temp.owner_event('reinstate');
            PERFORM pg_temp.owner_event('settle');
            PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,original,43)
                AND NOT pg_temp.inspect(who,original,43),'old approval');
            PERFORM pg_temp.check_that(pg_temp.issue(1,pending,attempt,43) IS NULL
                AND pg_temp.issue(who,pending,attempt,43) IS NULL,'lost successor replay');
            op:=gen_random_uuid();
            fresh:=pg_temp.issue(who,pg_temp.review(who,1,44),op,45);
            PERFORM pg_temp.check_that(fresh<>consumed AND pg_temp.inspect(who,fresh,46),
                'new approval only');
            PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,fresh,46),'retired session');
            IF cycle=2 THEN
                PERFORM pg_temp.check_that(NOT pg_temp.inspect(previous_session,fresh,46),
                    'previous session after repeated restore');
            END IF;
            previous_confirmation:=confirmation;
            previous_browser:=browser;
            previous_epoch:=current_epoch;
            previous_session:=who;
            RAISE SQLSTATE 'A2001';
        EXCEPTION WHEN SQLSTATE 'A2001' THEN NULL;
        END;
    END LOOP;
END $$;

-- A round trip to the same apparent source must still invalidate reopening.
DO $$
DECLARE browser uuid; confirmation uuid; change text; receipt uuid;
BEGIN
    SELECT review INTO STRICT receipt FROM staging_lab.latest WHERE slot=1;
    PERFORM pg_temp.check_that(pg_temp.inspect(1,receipt,12),'visible before restore');
    FOREACH change IN ARRAY ARRAY['account','repository','epoch','missing'] LOOP
        BEGIN
            browser:=gen_random_uuid();
            confirmation:=pg_temp.retire(browser,40);
            PERFORM pg_temp.check_that(confirmation IS NOT NULL,'pending confirmation');
            CASE change
              WHEN 'account' THEN
                UPDATE sources.accounts SET paused_at=now();
                UPDATE sources.accounts SET paused_at=NULL;
              WHEN 'repository' THEN
                UPDATE projects.repositories SET archived=true;
                UPDATE projects.repositories SET archived=false;
              WHEN 'missing' THEN DELETE FROM staging_lab.identity;
              WHEN 'epoch' THEN UPDATE staging_lab.identity SET epoch=gen_random_uuid();
            END CASE;
            PERFORM pg_temp.check_that(NOT pg_temp.reopen(browser,confirmation,41),change);
            PERFORM pg_temp.check_that((SELECT state='hold' FROM pg_temp.recovery),'still held');
            RAISE SQLSTATE 'A2001';
        EXCEPTION WHEN SQLSTATE 'A2001' THEN NULL;
        END;
    END LOOP;
    DELETE FROM staging_lab.identity;
    PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,receipt,13),'missing identity inspection');
    PERFORM pg_temp.check_that(pg_temp.retire(gen_random_uuid(),40) IS NULL,'missing identity retirement');
    PERFORM pg_temp.check_that(NOT EXISTS(SELECT FROM staging_lab.seal),'missing identity seal');
END $$;
