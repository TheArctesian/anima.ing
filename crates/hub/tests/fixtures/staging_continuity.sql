-- A2ah only. A model of the proposed design, not production code. Delete it
-- when the A2ai implementation tests land. Two disposable stores with
-- independent commits. The staging_lab tables are the staging store.
-- continuity_lab is a separate continuity record. A store function reads only
-- its own tables. The test moves each observation between the stores, and each
-- commit is its own transaction. The assumptions are in the header of
-- tests/it/projects/staging/lab.rs. Slots and session numbers only index the
-- fixture rows. They are not a proposed runtime key.
CREATE SCHEMA continuity_lab;
CREATE SCHEMA snapshot_lab;
REVOKE ALL ON SCHEMA continuity_lab, snapshot_lab FROM anima_runtime;

-- A withdrawal names one exact receipt. Nothing deletes or reuses a tombstone.
CREATE TABLE staging_lab.withdrawn (
    review uuid PRIMARY KEY REFERENCES staging_lab.reviews, slot int NOT NULL,
    revision int NOT NULL, withdrawn int NOT NULL
);

-- The per-service evidence that the continuity record settles. Source sync is
-- not part of it: the review target already binds the source generations.
CREATE FUNCTION staging_lab.service_stamp(which int) RETURNS bytea LANGUAGE sql STABLE AS $$
SELECT sha256(convert_to(jsonb_build_array(to_jsonb(s),
    (SELECT jsonb_agg(e ORDER BY actor) FROM staging_lab.entitlement e
        WHERE (e.project,e.service)=(s.project,s.service)),
    (SELECT to_jsonb(i) FROM staging_lab.installation i WHERE i.app=s.app),
    (SELECT jsonb_agg(r ORDER BY revision) FROM staging_lab.reviews r WHERE r.slot=s.slot),
    (SELECT jsonb_agg(w ORDER BY revision) FROM staging_lab.withdrawn w WHERE w.slot=s.slot)
)::text,'UTF8'))
FROM staging_lab.service s WHERE s.slot=which
$$;

-- Always one row. A missing service reads as a missing registration.
CREATE FUNCTION staging_lab.observe(which int)
RETURNS TABLE(registration uuid, epoch uuid, stamp bytea) LANGUAGE sql STABLE AS $$
SELECT (SELECT registration FROM staging_lab.service WHERE slot=which),
       (SELECT epoch FROM staging_lab.identity), staging_lab.service_stamp(which)
$$;

CREATE FUNCTION staging_lab.observe_all() RETURNS text LANGUAGE sql STABLE AS $$
SELECT coalesce(jsonb_agg(jsonb_build_object('registration',s.registration,
    'stamp',encode(staging_lab.service_stamp(s.slot),'hex')) ORDER BY s.slot),'[]')::text
FROM staging_lab.service s
$$;

-- Only the reviewing browser session can inspect its receipt, and never through a sibling.
CREATE FUNCTION staging_lab.inspectable(who int, which int, wanted uuid, tick int)
RETURNS boolean LANGUAGE sql STABLE AS $$
SELECT EXISTS (
    SELECT FROM staging_lab.latest r
    JOIN staging_lab.intents i USING(intent,slot)
    JOIN staging_lab.available a USING(slot,target,session_id)
    WHERE r.slot=which AND r.review=wanted AND i.session_id=who
        AND r.confirmed<=tick AND tick<a.until_tick
        AND NOT EXISTS (SELECT FROM staging_lab.withdrawn w WHERE w.review=r.review)
)
$$;

-- Compare and set on the current head. A current browser of the same operator
-- may withdraw. A retry of the same withdrawal reports the same result.
CREATE FUNCTION staging_lab.withdraw(who int, which int, expected int, wanted uuid, tick int)
RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
    IF NOT EXISTS (
        SELECT FROM staging_lab.auth caller
        JOIN staging_lab.reviews r ON r.slot=which AND r.review=wanted AND r.revision=expected
        JOIN staging_lab.intents i USING(intent,slot)
        JOIN staging_lab.auth reviewer ON reviewer.session_id=i.session_id
        WHERE caller.session_id=who AND caller.actor=reviewer.actor AND caller.kind='browser'
            AND caller.same_origin AND NOT caller.agent AND tick<caller.until_tick
    ) THEN RETURN false; END IF;
    IF EXISTS (SELECT FROM staging_lab.withdrawn WHERE review=wanted) THEN RETURN true; END IF;
    INSERT INTO staging_lab.withdrawn(review,slot,revision,withdrawn)
    SELECT review,slot,revision,tick FROM staging_lab.latest
    WHERE slot=which AND revision=expected AND review=wanted AND confirmed<=tick;
    RETURN FOUND;
END $$;

-- A supervised reconciliation after a known restore. It retires every earlier
-- session and approval. It never grants a new entitlement.
CREATE FUNCTION staging_lab.reconcile(fresh_epoch uuid, fresh_session int)
RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
    UPDATE staging_lab.identity SET epoch=fresh_epoch;
    IF NOT FOUND THEN RETURN false; END IF;
    UPDATE staging_lab.auth SET until_tick=0;
    UPDATE staging_lab.entitlement SET generation=generation+1, eligible=false;
    UPDATE staging_lab.service SET generation=generation+1, confirmed=false;
    UPDATE staging_lab.installation SET continuity=continuity+1, settled=false;
    INSERT INTO staging_lab.auth VALUES (fresh_session,11,'browser',true,false,2000);
    RETURN true;
END $$;

-- The continuity record. One tenant row with the recovery epoch and one row per
-- registration. A missing record is never created again by these functions.
CREATE TABLE continuity_lab.tenant (
    tenant int PRIMARY KEY CHECK(tenant=1), epoch uuid NOT NULL,
    state text NOT NULL CHECK(state IN ('ready','hold')),
    reopen uuid, session int, issued int
);
CREATE TABLE continuity_lab.services (
    registration uuid PRIMARY KEY, stamp bytea NOT NULL,
    state text NOT NULL CHECK(state IN ('ready','reserved','hold','retired')),
    operation uuid, until_tick int,
    CHECK((state='reserved')=(operation IS NOT NULL AND until_tick IS NOT NULL))
);
-- The test is the trusted initial writer of the record.
INSERT INTO continuity_lab.tenant(tenant,epoch,state) SELECT 1,epoch,'ready' FROM staging_lab.identity;
INSERT INTO continuity_lab.services(registration,stamp,state)
SELECT registration,staging_lab.service_stamp(slot),'ready' FROM staging_lab.service;

-- Any disagreement is sticky. A disagreement that names no exact registration
-- holds the tenant. A retired registration never becomes ready again. Only the
-- exact attempt that holds a live reservation may resume it.
CREATE FUNCTION continuity_lab.verdict(seen uuid, epoch_seen uuid, stamp_seen bytea, op uuid, tick int)
RETURNS text LANGUAGE plpgsql AS $$
DECLARE t continuity_lab.tenant%ROWTYPE; w continuity_lab.services%ROWTYPE;
BEGIN
    SELECT * INTO t FROM continuity_lab.tenant WHERE tenant=1 FOR UPDATE;
    IF NOT FOUND OR t.state<>'ready' THEN RETURN 'tenant'; END IF;
    IF epoch_seen IS DISTINCT FROM t.epoch THEN
        UPDATE continuity_lab.tenant SET state='hold' WHERE tenant=1;
        RETURN 'tenant';
    END IF;
    IF seen IS NULL THEN RETURN 'missing'; END IF;
    SELECT * INTO w FROM continuity_lab.services WHERE registration=seen FOR UPDATE;
    IF NOT FOUND THEN
        INSERT INTO continuity_lab.services(registration,stamp,state) VALUES (seen,'\x','hold');
        RETURN 'service';
    END IF;
    IF w.state='reserved' AND tick<w.until_tick THEN
        RETURN CASE WHEN w.operation=op THEN 'resume' ELSE 'busy' END;
    END IF;
    IF w.state='ready' AND w.stamp=stamp_seen THEN RETURN 'ready'; END IF;
    UPDATE continuity_lab.services SET state='hold',operation=NULL,until_tick=NULL
    WHERE registration=seen AND state<>'retired';
    RETURN 'service';
END $$;

-- The first commit of a change. The reservation names the exact operation.
CREATE FUNCTION continuity_lab.reserve(seen uuid, epoch_seen uuid, stamp_seen bytea, op uuid, tick int)
RETURNS text LANGUAGE plpgsql AS $$
DECLARE v text := continuity_lab.verdict(seen,epoch_seen,stamp_seen,op,tick);
BEGIN
    IF v='ready' THEN
        UPDATE continuity_lab.services SET state='reserved',operation=op,until_tick=tick+30
        WHERE registration=seen;
    END IF;
    RETURN v;
END $$;

-- The last commit of a change, inside the reservation. The stamp comes from the
-- staging transaction that committed the change. A new registration retires the
-- earlier one.
CREATE FUNCTION continuity_lab.settle(seen uuid, op uuid, now_seen uuid, stamp_now bytea, tick int)
RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
    UPDATE continuity_lab.services
    SET state=CASE WHEN now_seen=seen THEN 'ready' ELSE 'retired' END,
        stamp=CASE WHEN now_seen=seen THEN stamp_now ELSE stamp END,
        operation=NULL, until_tick=NULL
    WHERE registration=seen AND state='reserved' AND operation=op AND tick<until_tick;
    IF NOT FOUND THEN RETURN false; END IF;
    IF now_seen IS DISTINCT FROM seen AND now_seen IS NOT NULL THEN
        INSERT INTO continuity_lab.services(registration,stamp,state) VALUES (now_seen,stamp_now,'ready');
    END IF;
    RETURN true;
END $$;

-- An administrator fences the tenant before any caller can see restored rows.
CREATE FUNCTION continuity_lab.fence(fresh_epoch uuid, fresh_session int, tick int)
RETURNS uuid LANGUAGE plpgsql AS $$
DECLARE confirmation uuid := gen_random_uuid();
BEGIN
    UPDATE continuity_lab.tenant SET state='hold',epoch=fresh_epoch,reopen=confirmation,
        session=fresh_session,issued=tick WHERE tenant=1;
    IF NOT FOUND THEN RETURN NULL; END IF;
    UPDATE continuity_lab.services SET state='hold',operation=NULL,until_tick=NULL
    WHERE state IN ('ready','reserved');
    RETURN confirmation;
END $$;

-- An explicit, single-use reopening within five minutes. It adopts only the
-- reconciled registrations that the staging store still names. Orphans and
-- retired registrations keep their state for a separately reviewed retirement.
CREATE FUNCTION continuity_lab.reopen(fresh_session int, confirmation uuid, epoch_seen uuid, observed text, tick int)
RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
    UPDATE continuity_lab.tenant SET state='ready',reopen=NULL
    WHERE tenant=1 AND state='hold' AND reopen=confirmation AND session=fresh_session
        AND epoch=epoch_seen AND issued<=tick AND tick<issued+300;
    IF NOT FOUND THEN RETURN false; END IF;
    UPDATE continuity_lab.services w SET state='ready',stamp=decode(o->>'stamp','hex')
    FROM jsonb_array_elements(observed::jsonb) o
    WHERE w.registration=(o->>'registration')::uuid AND w.state='hold';
    INSERT INTO continuity_lab.services(registration,stamp,state)
    SELECT (o->>'registration')::uuid,decode(o->>'stamp','hex'),'ready'
    FROM jsonb_array_elements(observed::jsonb) o
    ON CONFLICT (registration) DO NOTHING;
    RETURN true;
END $$;

-- A restore copies every table of one store back from a labelled snapshot.
CREATE FUNCTION snapshot_lab.tables(store text) RETURNS text[] LANGUAGE sql IMMUTABLE AS $$
SELECT CASE store
    WHEN 'staging_lab' THEN ARRAY['identity','auth','service','entitlement','installation',
                                  'intents','reviews','withdrawn']
    WHEN 'continuity_lab' THEN ARRAY['tenant','services'] END
$$;

CREATE FUNCTION snapshot_lab.save(store text, label text) RETURNS void LANGUAGE plpgsql AS $$
DECLARE t text;
BEGIN
    FOREACH t IN ARRAY snapshot_lab.tables(store) LOOP
        EXECUTE format('DROP TABLE IF EXISTS snapshot_lab.%I', label||'_'||t);
        EXECUTE format('CREATE TABLE snapshot_lab.%I AS TABLE %I.%I', label||'_'||t, store, t);
    END LOOP;
END $$;

CREATE FUNCTION snapshot_lab.restore(store text, label text) RETURNS void LANGUAGE plpgsql AS $$
DECLARE t text;
BEGIN
    EXECUTE (SELECT 'TRUNCATE '||string_agg(format('%I.%I',store,x),',')
             FROM unnest(snapshot_lab.tables(store)) x);
    FOREACH t IN ARRAY snapshot_lab.tables(store) LOOP
        EXECUTE format('INSERT INTO %I.%I TABLE snapshot_lab.%I', store, t, label||'_'||t);
    END LOOP;
END $$;
