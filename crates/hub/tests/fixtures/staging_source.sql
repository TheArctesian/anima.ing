-- A2u. Simulate owner records on disposable Projects tables only. The same
-- account may return after detachment. Only uninterrupted associations count.
CREATE SCHEMA staging_lab;
REVOKE ALL ON SCHEMA staging_lab FROM anima_runtime;
INSERT INTO projects.projects(id,slug,name,created_at)
VALUES ('00000000-0000-0000-0000-000000000006','demo','Demo',now());
ALTER TABLE projects.repositories ADD COLUMN association uuid NOT NULL DEFAULT gen_random_uuid();
CREATE FUNCTION staging_lab.version_source() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP='INSERT' OR
       (OLD.project_id,OLD.id,OLD.account_id,OLD.forge,OLD.external_id,OLD.private,OLD.archived,OLD.fork,
        OLD.left_out_at,OLD.gone_at) IS DISTINCT FROM
       (NEW.project_id,NEW.id,NEW.account_id,NEW.forge,NEW.external_id,NEW.private,NEW.archived,NEW.fork,
        NEW.left_out_at,NEW.gone_at) THEN
        NEW.association:=gen_random_uuid();
    ELSE
        NEW.association:=OLD.association;
    END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER version_source BEFORE INSERT OR UPDATE ON projects.repositories
    FOR EACH ROW EXECUTE FUNCTION staging_lab.version_source();

-- Resuming a paused account needs a fresh review even for the same repository.
ALTER TABLE sources.accounts ADD COLUMN eligibility uuid NOT NULL DEFAULT gen_random_uuid();
CREATE FUNCTION staging_lab.version_account() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (OLD.paused_at,OLD.source,OLD.instance_key) IS DISTINCT FROM
       (NEW.paused_at,NEW.source,NEW.instance_key) THEN
        NEW.eligibility:=gen_random_uuid();
    ELSE
        NEW.eligibility:=OLD.eligibility;
    END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER version_account BEFORE UPDATE ON sources.accounts
    FOR EACH ROW EXECUTE FUNCTION staging_lab.version_account();

INSERT INTO sources.accounts(id,source,label,instance_key,next_sync_at,created_at)
VALUES ('00000000-0000-0000-0000-0000000000aa','github','fixture','synthetic-owner',now(),now());
INSERT INTO projects.repositories(id,project_id,account_id,forge,external_id,full_name,html_url,
     default_branch,private,archived,fork,original,first_seen_at,updated_at)
VALUES ('00000000-0000-0000-0000-0000000000ac','00000000-0000-0000-0000-000000000006','00000000-0000-0000-0000-0000000000aa',
       'github','123','test/demo','https://example.invalid/demo','dev',false,false,false,'{}',now(),now());
