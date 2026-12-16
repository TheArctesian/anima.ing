-- One synthetic tenant. Only the test creates its trusted initial witness.
-- Simulated external state outlives selective restoration of the staging_lab tables.
CREATE TEMP TABLE recovery (
    tenant int PRIMARY KEY CHECK(tenant=1), epoch uuid NOT NULL,
    stamp bytea NOT NULL, state text NOT NULL CHECK(state IN ('ready','reserved','hold'))
);
INSERT INTO recovery SELECT 1,epoch,fingerprint,'ready' FROM staging_lab.identity, staging_lab.seal;

CREATE FUNCTION pg_temp.allowed() RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
    -- Sticky hold for any disagreement, including missing witness evidence.
    PERFORM 1 FROM pg_temp.recovery WHERE tenant=1 FOR UPDATE;
    IF EXISTS (
        SELECT FROM pg_temp.recovery w, staging_lab.identity i, staging_lab.seal s
        WHERE w.tenant=1 AND w.state='ready' AND w.epoch=i.epoch AND w.stamp=s.fingerprint
    ) THEN RETURN true; END IF;
    UPDATE pg_temp.recovery SET state='hold';
    RETURN false;
END $$;

CREATE FUNCTION pg_temp.review(who int, slot_number int, tick int) RETURNS uuid LANGUAGE plpgsql AS $$
DECLARE answer uuid;
BEGIN
    IF NOT pg_temp.allowed() THEN RETURN NULL; END IF;
    SELECT staging_lab.propose(who,slot_number,tick) INTO answer;
    UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);
    RETURN answer;
END $$;

CREATE FUNCTION pg_temp.issue(who int, wanted uuid, operation uuid, tick int, lost boolean DEFAULT false)
RETURNS uuid LANGUAGE plpgsql AS $$
DECLARE answer uuid;
BEGIN
    IF NOT pg_temp.allowed() THEN RETURN NULL; END IF;
    PERFORM 1 FROM staging_lab.intents i
        JOIN staging_lab.service s USING(slot)
        JOIN sources.accounts a ON a.id=s.account
        WHERE i.intent=wanted AND i.session_id=who FOR SHARE OF a;
    IF NOT FOUND THEN RETURN NULL; END IF;
    -- Lock the repository before the final READ COMMITTED recheck. The next
    -- statement must re-evaluate the full proposal after waiting for a sync.
    PERFORM 1 FROM staging_lab.intents i
        JOIN staging_lab.service s USING(slot)
        JOIN projects.repositories r ON r.id=s.repository AND r.project_id=s.project
        WHERE i.intent=wanted AND i.session_id=who FOR SHARE OF r;
    IF NOT FOUND THEN RETURN NULL; END IF;
    UPDATE pg_temp.recovery SET state='reserved';
    SELECT staging_lab.confirm(who,wanted,operation,tick) INTO answer;
    -- Model a committed database result with an unknown witness update.
    IF lost THEN RETURN NULL; END IF;
    UPDATE pg_temp.recovery SET state='ready', stamp=(SELECT fingerprint FROM staging_lab.seal);
    RETURN answer;
END $$;

CREATE FUNCTION pg_temp.inspect(who int, expected uuid, tick int) RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
    IF NOT pg_temp.allowed() THEN RETURN false; END IF;
    RETURN EXISTS (
        SELECT FROM staging_lab.latest r
        JOIN staging_lab.intents i USING(intent,slot)
        JOIN staging_lab.available a USING(slot,target,session_id)
        WHERE r.review=expected AND i.session_id=who AND r.confirmed<=tick AND tick<a.until_tick
    );
END $$;

CREATE FUNCTION pg_temp.check_that(ok boolean, reason text) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    IF ok IS NOT TRUE THEN RAISE EXCEPTION 'A2u refusal failed: %',reason; END IF;
END $$;

-- Stand-in for a trusted, serialized event from a current owner. A restore is never
-- such an event. This fixture does not implement authentication or durable delivery.
CREATE FUNCTION pg_temp.owner_event(event text) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    IF NOT pg_temp.allowed() THEN RAISE EXCEPTION 'held tenant'; END IF;
    CASE event
      WHEN 'unconfirm','confirm','service' THEN
        UPDATE staging_lab.service SET generation=generation+1, confirmed=event<>'unconfirm' WHERE slot=1;
      WHEN 'revoke','reinstate','entitlement' THEN
        UPDATE staging_lab.entitlement SET generation=generation+1, eligible=event<>'revoke' WHERE service=(SELECT service FROM staging_lab.service WHERE slot=1);
      WHEN 'installation' THEN
        UPDATE staging_lab.installation SET installation=installation+1 WHERE app=31;
      WHEN 'enrollment' THEN UPDATE staging_lab.installation SET enrollment=enrollment+1 WHERE app=31;
      WHEN 'device' THEN UPDATE staging_lab.installation SET device=device+1 WHERE app=31;
      WHEN 'uncertain','settle' THEN
        UPDATE staging_lab.installation SET settled=event='settle',
          continuity=continuity+CASE WHEN event='uncertain' THEN 1 ELSE 0 END WHERE app=31;
      ELSE RAISE EXCEPTION 'unknown event';
    END CASE;
    UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);
END $$;
