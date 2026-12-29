-- A5d. One trusted, pre-authorized operator and a single public source in
-- this disposable database. Keep A5c's ordinary controls and visibility view.
DELETE FROM visibility.receipt;
DELETE FROM visibility.jobs WHERE audience IS DISTINCT FROM 'ordinary';

-- The handle exists before either signal. The saved authorization includes
-- the review, association, owner generation and the exact synthetic target.
CREATE TABLE visibility.intent (
    handle uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    approved decision_review NOT NULL,
    owner_id int NOT NULL,
    generation int NOT NULL,
    consumed uuid UNIQUE
);
INSERT INTO visibility.intent(approved, owner_id, generation)
SELECT d, p.id, p.generation FROM decision_review d, visibility.principal p WHERE p.id=1;

-- Preserve the exact terminal observations separately from mutable records.
-- No worker or queue transition. The synthetic clock in A5c is fixed at 40.
CREATE TABLE visibility.checkpoint (
    request uuid PRIMARY KEY,
    decision decision_receipt NOT NULL,
    terminal visibility.jobs NOT NULL,
    summary visibility.receipt NOT NULL
);

CREATE FUNCTION visibility.capture() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    bound visibility.intent;
    terminal visibility.jobs;
    summary visibility.receipt;
BEGIN
    UPDATE visibility.intent SET consumed=NEW.receipt
    WHERE (approved).revision=NEW.revision AND consumed IS NULL
    RETURNING * INTO STRICT bound;
    -- K10 names the source event operator or push. A poll discovers a
    -- missed push. Keep the actual delivery path in NEW.first_signal only.
    INSERT INTO visibility.jobs(id,work_type,kind,os,architecture,project_id,forge,owner,name,
        parameters,limit_seconds,limit_idle_seconds,limit_memory_bytes,limit_disk_bytes,
        limit_orphan_seconds,state,created_at,state_changed_at,attempt,ended_at,audience,decision)
    VALUES (gen_random_uuid(),'build','container','linux','x86_64',NEW.project_id,'github','me','source',
        jsonb_build_object('recipe','source_image_v1','commit',NEW.sha,'target',NEW.target,
            'strategy','auto','trigger','push','origin','default_branch'),
        3900,300,2147483648,22548578304,90,'done',now(),now(),1,now(),'automatic',72)
    RETURNING * INTO terminal;
    -- No key is enrolled for this receipt. Only the original operator can recover.
    INSERT INTO visibility.receipt
    VALUES (terminal.decision,terminal.id,terminal.attempt,terminal.project_id,
        bound.owner_id,bound.generation,-1,-1,30,60,true)
    RETURNING * INTO summary;
    INSERT INTO visibility.checkpoint VALUES(bound.handle,NEW,terminal,summary);
    RETURN NEW;
END $$;
CREATE TRIGGER capture AFTER INSERT ON decision_receipt
    FOR EACH ROW EXECUTE FUNCTION visibility.capture();
