-- A2u only. Begin with two proposed services in one project, neither opted in.
UPDATE staging_lab.service SET confirmed=false;
UPDATE staging_lab.entitlement SET eligible=false;
UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);

CREATE VIEW staging_lab.setup_available AS
SELECT s.slot, change.action, NULL::uuid AS required_browser,
    jsonb_build_array(s.project,s.service,s.app,s.generation,e.actor,e.generation,
                      s.registration,(SELECT epoch FROM staging_lab.identity)) AS target
FROM staging_lab.service s JOIN staging_lab.entitlement e USING(project,service)
CROSS JOIN (VALUES ('register'),('enable'),('disable'),('retire')) AS change(action)
WHERE e.actor=11 AND CASE change.action
    WHEN 'register' THEN NOT s.confirmed AND NOT e.eligible
    WHEN 'enable' THEN s.confirmed AND NOT e.eligible
    WHEN 'disable' THEN s.confirmed AND e.eligible
    WHEN 'retire' THEN s.confirmed
    ELSE false END;

-- The caller locks the same operator and browser for preview and confirmation.
CREATE FUNCTION pg_temp.setup_preview(who uuid, which int, change text, tick int)
RETURNS uuid LANGUAGE plpgsql AS $$
DECLARE proposal uuid;
BEGIN
    IF NOT pg_temp.allowed() THEN RETURN NULL; END IF;
    INSERT INTO staging_lab.setup(browser,action,slot,target,issued)
    SELECT who,action,slot,target,tick FROM staging_lab.setup_available
    WHERE (required_browser IS NULL OR required_browser=who) AND slot=which AND action=change AND tick>=0 RETURNING id INTO proposal;
    UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);
    RETURN proposal;
END $$;

CREATE FUNCTION pg_temp.setup_check(who uuid, wanted uuid, tick int)
RETURNS text LANGUAGE plpgsql AS $$
BEGIN
    IF NOT pg_temp.allowed() THEN RETURN NULL; END IF;
    RETURN (SELECT i.action FROM staging_lab.setup i
        JOIN staging_lab.setup_available USING(action,slot,target)
        WHERE (required_browser IS NULL OR required_browser=who) AND i.id=wanted AND i.browser=who AND NOT i.used
        AND tick>=i.issued AND tick::bigint<i.issued::bigint+300);
END $$;

-- Called only after Rust verifies the current browser and claims a fresh step for enable.
CREATE FUNCTION pg_temp.setup_commit(who uuid, wanted uuid, tick int)
RETURNS boolean LANGUAGE plpgsql AS $$
DECLARE change text; which int;
BEGIN
    change:=pg_temp.setup_check(who,wanted,tick);
    IF change IS NULL THEN RETURN false; END IF;
    UPDATE staging_lab.setup SET used=true WHERE id=wanted AND NOT used RETURNING slot INTO STRICT which;
    IF change IN ('register','retire') THEN
        UPDATE staging_lab.service SET registration=gen_random_uuid(),
            generation=generation+1, confirmed=change='register' WHERE slot=which;
    END IF;
    IF change IN ('enable','disable','retire') THEN
        UPDATE staging_lab.entitlement e SET generation=e.generation+1, eligible=change='enable'
        FROM staging_lab.service s WHERE s.slot=which AND e.project=s.project AND e.service=s.service AND e.actor=11;
    END IF;
    UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);
    RETURN true;
END $$;
