-- Inputs are synthetic browser session IDs, owner observations and server clock ticks.
DO $$
DECLARE i uuid; other uuid; first_id uuid; second_id uuid; who int;
        attempt uuid := gen_random_uuid(); second_attempt uuid := gen_random_uuid();
BEGIN
    FOREACH who IN ARRAY ARRAY[3,4,5,6,7,8] LOOP
        PERFORM pg_temp.check_that(pg_temp.review(who,1,10) IS NULL,'non-browser, agent or ineligible');
    END LOOP;
    PERFORM pg_temp.owner_event('unconfirm');
    PERFORM pg_temp.check_that(pg_temp.review(1,1,10) IS NULL,'unconfirmed service');
    PERFORM pg_temp.owner_event('confirm');
    PERFORM pg_temp.owner_event('revoke');
    PERFORM pg_temp.check_that(pg_temp.review(1,1,10) IS NULL,'inactive operator');
    PERFORM pg_temp.owner_event('reinstate');
    SELECT pg_temp.review(1,1,10) INTO i;
    SELECT pg_temp.review(1,1,10) INTO other;
    PERFORM pg_temp.check_that(i IS NOT NULL AND other<>i,'two independent previews');
    FOREACH who IN ARRAY ARRAY[2,3,4,5,6,7,8] LOOP
        PERFORM pg_temp.check_that(pg_temp.issue(who,i,attempt,11) IS NULL,'crossed session or authority');
    END LOOP;
    PERFORM pg_temp.check_that(pg_temp.issue(1,i,attempt,9) IS NULL,'clock before proposal');
    -- Use a separate slot to test the exact deadline and an earlier browser expiry.
    DECLARE expiring uuid;
    BEGIN
        SELECT pg_temp.review(1,2,10) INTO expiring;
        PERFORM pg_temp.check_that(expiring IS NOT NULL,'expiry control');
        PERFORM pg_temp.check_that(pg_temp.issue(9,pg_temp.review(9,2,10),attempt,20) IS NULL,'expired session');
        PERFORM pg_temp.check_that(pg_temp.issue(1,expiring,attempt,310) IS NULL,'expired proposal');
    END;
    SELECT pg_temp.issue(1,i,attempt,309) INTO first_id;
    PERFORM pg_temp.check_that(first_id IS NOT NULL AND pg_temp.inspect(1,first_id,310),'issued');
    PERFORM pg_temp.check_that(pg_temp.issue(1,i,attempt,320)=first_id,'recover lost response');
    PERFORM pg_temp.check_that(pg_temp.issue(2,i,attempt,320) IS NULL,'no transfer on retry');
    PERFORM pg_temp.check_that(pg_temp.issue(1,i,second_attempt,309) IS NULL,'one use');
    PERFORM pg_temp.check_that(pg_temp.issue(1,other,second_attempt,309) IS NULL,'stale first proposal');
    SELECT pg_temp.review(1,1,330) INTO other;
    PERFORM pg_temp.check_that(pg_temp.issue(1,other,attempt,331) IS NULL,'attempt collision');
    SELECT pg_temp.issue(1,other,second_attempt,332) INTO second_id;
    PERFORM pg_temp.check_that(second_id<>first_id AND pg_temp.inspect(1,second_id,333),'supersession');
    PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,first_id,333),'superseded inspection');
    PERFORM pg_temp.check_that(pg_temp.issue(1,i,attempt,334) IS NULL,'superseded recovery');
    PERFORM pg_temp.check_that(pg_temp.review(1,1,1) IS NULL,'backdated successor');
    PERFORM pg_temp.check_that(pg_temp.issue(1,other,second_attempt,331) IS NULL,'backdated retry');
    PERFORM pg_temp.check_that((SELECT count(*)=2 FROM staging_lab.reviews),'no duplicate receipt');
END $$;

DO $$
DECLARE i uuid; stmt text;
BEGIN
    FOREACH stmt IN ARRAY ARRAY[
        'service','entitlement','installation','enrollment','device','uncertain'
    ] LOOP
        SELECT pg_temp.review(1,1,400) INTO i;
        PERFORM pg_temp.check_that(i IS NOT NULL,'current preview');
        PERFORM pg_temp.owner_event(stmt);
        PERFORM pg_temp.check_that(pg_temp.issue(1,i,gen_random_uuid(),401) IS NULL,stmt);
    END LOOP;
    PERFORM pg_temp.owner_event('settle');
    PERFORM pg_temp.check_that(pg_temp.issue(1,i,gen_random_uuid(),402) IS NULL,'lost continuity stays invalid');
END $$;

-- Set the positive control for slot 1 and an independent first proposal for slot 2.
CREATE TEMP TABLE control AS SELECT pg_temp.review(1,1,500) AS one, gen_random_uuid() AS operation;
ALTER TABLE control ADD COLUMN current_id uuid;
UPDATE control SET current_id=pg_temp.issue(1,one,operation,501);
ALTER TABLE control ADD COLUMN two uuid;
UPDATE control SET two=pg_temp.review(1,2,502);
DO $$
DECLARE c control%ROWTYPE;
        op uuid:=gen_random_uuid();
BEGIN
    SELECT * INTO STRICT c FROM control;
    PERFORM pg_temp.check_that(pg_temp.inspect(1,c.current_id,503) AND c.two IS NOT NULL,'prior control');
    -- The subtransactions isolate each simulated disaster. There is no product reset operation.
    BEGIN
        PERFORM pg_temp.check_that(pg_temp.issue(1,c.two,op,504,true) IS NULL,'ambiguous first commit');
        PERFORM pg_temp.check_that(EXISTS(SELECT FROM staging_lab.reviews WHERE attempt=op),'committed first review');
        PERFORM pg_temp.check_that(pg_temp.issue(1,c.two,op,505) IS NULL,'ambiguous retry');
        PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,c.current_id,505),'unrelated slot held');
        PERFORM pg_temp.check_that(pg_temp.review(1,1,505) IS NULL,'tenant preview held');
        RAISE SQLSTATE 'A2001';
    EXCEPTION WHEN SQLSTATE 'A2001' THEN NULL;
    END;
    BEGIN
        DELETE FROM pg_temp.recovery;
        PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,c.current_id,505),'missing evidence');
        PERFORM pg_temp.check_that(pg_temp.issue(1,c.two,op,505) IS NULL,'missing witness blocks issuance');
        RAISE SQLSTATE 'A2001';
    EXCEPTION WHEN SQLSTATE 'A2001' THEN NULL;
    END;
    BEGIN
        UPDATE staging_lab.identity SET epoch=gen_random_uuid();
        PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,c.current_id,505),'different epoch');
        RAISE SQLSTATE 'A2001';
    EXCEPTION WHEN SQLSTATE 'A2001' THEN NULL;
    END;
END $$;

-- Owner-only restores must block even if intents, rollbacks and reviews did not change.
CREATE TEMP TABLE original_service AS TABLE staging_lab.service;
CREATE TEMP TABLE original_grant AS TABLE staging_lab.entitlement;
CREATE TEMP TABLE original_installation AS TABLE staging_lab.installation;
DO $$
DECLARE c control%ROWTYPE; event text;
BEGIN
    SELECT * INTO STRICT c FROM control;
    FOREACH event IN ARRAY ARRAY['revoke','service','enrollment','installation'] LOOP
        BEGIN
            PERFORM pg_temp.owner_event(event);
            PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,c.current_id,520),'invalidated '||event);
            PERFORM pg_temp.check_that(pg_temp.allowed(),'verified owner change');
            IF event='revoke' THEN
                TRUNCATE staging_lab.entitlement;
                INSERT INTO staging_lab.entitlement TABLE original_grant;
            ELSIF event='service' THEN
                TRUNCATE staging_lab.service;
                INSERT INTO staging_lab.service TABLE original_service;
            ELSE
                TRUNCATE staging_lab.installation;
                INSERT INTO staging_lab.installation TABLE original_installation;
            END IF;
            PERFORM pg_temp.check_that(pg_temp.issue(1,c.one,c.operation,521) IS NULL,'restored owner retry '||event);
            PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,c.current_id,522),'restored owner inspection');
            PERFORM pg_temp.check_that(pg_temp.review(1,2,523) IS NULL,'other slot held');
            PERFORM pg_temp.check_that((SELECT state='hold' FROM pg_temp.recovery),'owner rollback hold');
            RAISE SQLSTATE 'A2001';
        EXCEPTION WHEN SQLSTATE 'A2001' THEN NULL;
        END;
    END LOOP;
END $$;

-- Restore exactly the previous review and intent set. The independent evidence is newer.
CREATE TEMP TABLE old_reviews AS TABLE staging_lab.reviews;
CREATE TEMP TABLE old_intents AS TABLE staging_lab.intents;
DO $$
DECLARE c control%ROWTYPE; replacement uuid; current_id uuid;
BEGIN
    SELECT * INTO STRICT c FROM control;
    SELECT pg_temp.review(1,1,600) INTO replacement;
    SELECT pg_temp.issue(1,replacement,gen_random_uuid(),601) INTO current_id;
    PERFORM pg_temp.check_that(pg_temp.inspect(1,current_id,602),'newer review');
    PERFORM pg_temp.check_that(current_id<>c.current_id,'new identity');
    TRUNCATE staging_lab.reviews, staging_lab.intents;
    INSERT INTO staging_lab.intents TABLE old_intents;
    INSERT INTO staging_lab.reviews TABLE old_reviews;
    PERFORM pg_temp.check_that(EXISTS(SELECT FROM staging_lab.latest WHERE review=c.current_id),'old head restored');
    PERFORM pg_temp.check_that(pg_temp.issue(1,c.one,c.operation,610) IS NULL,'restored retry denied');
    PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,c.current_id,610),'restored head denied');
    PERFORM pg_temp.check_that(pg_temp.issue(1,c.two,gen_random_uuid(),610) IS NULL,'other service held');
    PERFORM pg_temp.check_that((SELECT state='hold' FROM pg_temp.recovery),'sticky tenant hold');
END $$;
