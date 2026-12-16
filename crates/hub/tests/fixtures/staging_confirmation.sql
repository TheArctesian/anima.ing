-- A2u. Only in an isolated sqlx test database. All owner records are synthetic.
CREATE TABLE staging_lab.identity (singleton boolean PRIMARY KEY CHECK(singleton), epoch uuid NOT NULL);
INSERT INTO staging_lab.identity VALUES (true,gen_random_uuid());
CREATE TABLE staging_lab.auth (
    session_id int PRIMARY KEY, actor int NOT NULL, kind text NOT NULL,
    same_origin boolean NOT NULL, agent boolean NOT NULL, until_tick int NOT NULL
);
INSERT INTO staging_lab.auth VALUES
    (1,11,'browser',true,false,2000), (2,11,'browser',true,false,2000),
    (3,11,'login',true,false,2000), (4,11,'linked',true,false,2000),
    (5,11,'key',true,false,2000), (6,11,'browser',false,false,2000),
    (7,11,'browser',true,true,2000), (8,12,'browser',true,false,2000),
    (9,11,'browser',true,false,20);

CREATE TABLE staging_lab.service (
    slot int PRIMARY KEY, project uuid NOT NULL REFERENCES projects.projects(id) ON DELETE CASCADE,
    service uuid NOT NULL, registration uuid NOT NULL DEFAULT gen_random_uuid(),
    repository uuid NOT NULL, account uuid NOT NULL,
    generation int NOT NULL, confirmed boolean NOT NULL, app int NOT NULL,
    UNIQUE(project,service)
);
CREATE TABLE staging_lab.entitlement (
    project uuid NOT NULL REFERENCES projects.projects(id) ON DELETE CASCADE, actor int NOT NULL, generation int NOT NULL,
    service uuid NOT NULL, eligible boolean NOT NULL, PRIMARY KEY(project,actor,service)
);
CREATE TABLE staging_lab.installation (
    app int PRIMARY KEY, device int NOT NULL, installation int NOT NULL,
    enrollment int NOT NULL, settled boolean NOT NULL, continuity int NOT NULL
);
INSERT INTO staging_lab.service(slot,project,service,repository,account,generation,confirmed,app)
SELECT candidate.slot,r.project_id,candidate.id,r.id,r.account_id,1,true,candidate.app
FROM projects.repositories r
CROSS JOIN (VALUES
   (1,'00000000-0000-0000-0000-000000000007'::uuid,31),
   (2,'00000000-0000-0000-0000-000000000017'::uuid,32)
) candidate(slot,id,app);
INSERT INTO staging_lab.entitlement SELECT project,11,1,service,true FROM staging_lab.service;
INSERT INTO staging_lab.installation VALUES (31,41,51,61,true,1), (32,42,52,62,true,1);

-- The independent operator entitlement and the confirmed service must both exist.
CREATE VIEW staging_lab.available AS
SELECT s.slot, a.session_id, a.until_tick,
       jsonb_build_array('staging',s.project,s.service,s.generation,
           a.actor,e.generation,s.app,i.device,i.installation,i.enrollment,i.continuity,
           s.registration,r.id,r.account_id,r.forge,r.external_id,r.association,src.eligibility,
           (SELECT epoch FROM staging_lab.identity)) AS target
FROM staging_lab.auth a
JOIN staging_lab.entitlement e ON e.actor=a.actor AND e.eligible
JOIN staging_lab.service s ON s.project=e.project AND s.service=e.service AND s.confirmed
JOIN staging_lab.installation i ON i.app=s.app AND i.settled
JOIN projects.repositories r ON (r.project_id,r.id,r.account_id)=(s.project,s.repository,s.account)
    AND r.gone_at IS NULL AND r.left_out_at IS NULL AND NOT r.archived AND NOT r.private AND NOT r.fork
JOIN sources.accounts src ON src.id=r.account_id AND src.source=r.forge AND src.paused_at IS NULL
WHERE a.kind='browser' AND a.same_origin AND NOT a.agent;

CREATE TABLE staging_lab.intents (
    intent uuid PRIMARY KEY DEFAULT gen_random_uuid(), slot int NOT NULL,
    session_id int NOT NULL, target jsonb NOT NULL,
    issued int NOT NULL, predecessor uuid,
    UNIQUE(intent,slot)
);
CREATE TABLE staging_lab.reviews (
    review uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slot int NOT NULL, revision int NOT NULL CHECK(revision>0),
    intent uuid UNIQUE NOT NULL, attempt uuid UNIQUE NOT NULL,
    confirmed int NOT NULL,
    UNIQUE(slot,revision), FOREIGN KEY(intent,slot) REFERENCES staging_lab.intents(intent,slot)
);
CREATE VIEW staging_lab.latest AS
SELECT DISTINCT ON (slot) * FROM staging_lab.reviews ORDER BY slot,revision DESC;

-- One-shot operator setup proposals. Only the test can supply trusted browser observations.
CREATE TABLE staging_lab.setup (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(), browser uuid NOT NULL,
    action text NOT NULL, slot int NOT NULL, target jsonb NOT NULL, issued int NOT NULL,
    used boolean NOT NULL DEFAULT false
);

-- Synthetic single-tenant restore evidence covers pending intents as well as receipts.
CREATE VIEW staging_lab.seal AS
SELECT sha256(convert_to(jsonb_build_array(
    (SELECT jsonb_agg(s ORDER BY slot) FROM staging_lab.service s),
    (SELECT jsonb_agg(e ORDER BY project,actor,service) FROM staging_lab.entitlement e),
    (SELECT jsonb_agg(t ORDER BY app) FROM staging_lab.installation t),
    (SELECT jsonb_agg(a ORDER BY session_id) FROM staging_lab.auth a),
    (SELECT jsonb_agg(c ORDER BY id) FROM staging_lab.setup c),
    (SELECT jsonb_agg(i ORDER BY intent) FROM staging_lab.intents i),
    (SELECT jsonb_agg(r ORDER BY review) FROM staging_lab.reviews r)
)::text, 'UTF8')) AS fingerprint;

CREATE FUNCTION staging_lab.propose(who int, which int, tick int) RETURNS uuid LANGUAGE sql AS $$
    INSERT INTO staging_lab.intents(slot,session_id,target,issued,predecessor)
    SELECT a.slot,who,a.target,tick,l.review FROM staging_lab.available a
    LEFT JOIN staging_lab.latest l USING(slot)
    WHERE a.session_id=who AND a.slot=which AND a.until_tick>tick
      AND tick>=0 AND (l.confirmed IS NULL OR tick>=l.confirmed)
    RETURNING intent
$$;

-- The client supplies only the exact intent and attempt. Identity and time are fixture inputs.
CREATE FUNCTION staging_lab.confirm(who int, wanted uuid, operation uuid, tick int)
RETURNS uuid LANGUAGE plpgsql AS $$
DECLARE selected staging_lab.intents%ROWTYPE;
        previous staging_lab.reviews%ROWTYPE;
        result uuid;
BEGIN
    SELECT i.* INTO selected FROM staging_lab.intents i
    JOIN staging_lab.available a USING(slot,session_id,target)
    WHERE i.intent=wanted AND i.session_id=who AND i.issued<=tick AND a.until_tick>tick;
    IF NOT FOUND OR operation IS NULL OR operation='00000000-0000-0000-0000-000000000000' THEN
        RETURN NULL;
    END IF;
    SELECT * INTO previous FROM staging_lab.latest WHERE slot=selected.slot;
    IF previous.confirmed>tick THEN RETURN NULL; END IF;
    IF previous.intent=wanted AND previous.attempt=operation AND previous.confirmed<=tick THEN
        RETURN previous.review;
    END IF;
    IF tick::bigint>=selected.issued::bigint+300 OR previous.review IS DISTINCT FROM selected.predecessor THEN
        RETURN NULL;
    END IF;
    INSERT INTO staging_lab.reviews(slot,revision,intent,attempt,confirmed)
    VALUES (selected.slot,coalesce(previous.revision,0)+1,wanted,operation,tick)
    ON CONFLICT DO NOTHING RETURNING review INTO result;
    RETURN result;
END $$;

-- One synthetic tenant. Only the test creates its trusted initial witness.
-- Simulated external state outlives selective restoration of the staging_lab tables.
CREATE TABLE staging_lab.witness (
    tenant int PRIMARY KEY CHECK(tenant=1), epoch uuid NOT NULL,
    stamp bytea NOT NULL, state text NOT NULL CHECK(state IN ('ready','reserved','hold'))
);
INSERT INTO staging_lab.witness SELECT 1,epoch,fingerprint,'ready' FROM staging_lab.identity, staging_lab.seal;
