-- A2h only. One trusted coordinator stops callers before restoring the tenant.
-- A matching rollback of both stores cannot be detected from their contents.
-- During recovery even a change back to the same source needs reconciliation.
ALTER VIEW staging_lab.seal RENAME TO records;
CREATE VIEW staging_lab.seal AS
SELECT sha256(convert_to(jsonb_build_array(
    encode(records.fingerprint,'hex'), identity.epoch,
    (SELECT jsonb_agg(jsonb_build_array(
        s.slot, r.project_id, r.id, r.account_id, r.forge, r.external_id, r.association,
        r.private, r.archived, r.fork, r.gone_at IS NOT NULL, r.left_out_at IS NOT NULL,
        a.id, a.source, a.eligibility, a.paused_at IS NOT NULL
    ) ORDER BY s.slot)
    FROM staging_lab.service s
    LEFT JOIN projects.repositories r ON r.id=s.repository
    LEFT JOIN sources.accounts a ON a.id=s.account)
)::text,'UTF8')) AS fingerprint
FROM staging_lab.records records CROSS JOIN staging_lab.identity identity;

-- The synthetic browser UUID comes from outside the snapshot. Session numbers
-- only index the fixture rows. Sequence allocation survives savepoint rollback.
CREATE TEMP SEQUENCE browser_slot AS int START 100;
ALTER TABLE staging_lab.witness ADD COLUMN browser uuid, ADD COLUMN session_id int,
    ADD COLUMN proposal uuid, ADD COLUMN issued int;
CREATE OR REPLACE TEMP VIEW recovery AS SELECT * FROM staging_lab.witness;
UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);

CREATE FUNCTION pg_temp.retire(fresh_browser uuid, tick int)
RETURNS uuid LANGUAGE plpgsql AS $$
DECLARE new_epoch uuid; fresh_session int; confirmation uuid;
BEGIN
    UPDATE pg_temp.recovery SET state='hold', proposal=NULL;
    IF NOT FOUND OR fresh_browser IS NULL OR tick<0 THEN RETURN NULL; END IF;
    -- identity.singleton permits at most one row. Never create a missing one.
    UPDATE staging_lab.identity SET epoch=gen_random_uuid() RETURNING epoch INTO new_epoch;
    IF NOT FOUND THEN RETURN NULL; END IF;
    UPDATE staging_lab.auth SET until_tick=0;
    UPDATE staging_lab.entitlement SET generation=generation+1,eligible=false;
    UPDATE staging_lab.service SET generation=generation+1,confirmed=false;
    UPDATE staging_lab.installation SET continuity=continuity+1,settled=false;
    fresh_session:=nextval('pg_temp.browser_slot');
    INSERT INTO staging_lab.auth VALUES(fresh_session,11,'browser',true,false,2000);
    UPDATE pg_temp.recovery SET epoch=new_epoch,stamp=(SELECT fingerprint FROM staging_lab.seal),
        browser=fresh_browser,session_id=fresh_session,proposal=gen_random_uuid(),issued=tick
        RETURNING proposal INTO confirmation;
    RETURN confirmation;
END $$;

-- The caller represents independent confirmation after administrative checks.
-- Reopening only clears the hold. It never restores authority to stage a service.
CREATE FUNCTION pg_temp.reopen(who uuid, confirmation uuid, tick int)
RETURNS boolean LANGUAGE plpgsql AS $$
BEGIN
    UPDATE pg_temp.recovery w SET state='ready',proposal=NULL
    FROM staging_lab.identity i, staging_lab.seal s, staging_lab.auth a
    WHERE w.state='hold' AND w.proposal=confirmation AND w.browser=who
        AND w.epoch=i.epoch AND w.stamp=s.fingerprint
        AND w.issued<=tick AND tick::bigint<w.issued::bigint+300
        AND a.session_id=w.session_id AND a.actor=11 AND a.kind='browser'
        AND a.same_origin AND NOT a.agent AND tick<a.until_tick;
    RETURN FOUND;
END $$;
