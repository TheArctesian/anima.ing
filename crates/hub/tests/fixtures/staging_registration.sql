-- The same service slot and counters can be reused after registration. Old
-- evidence and proposals must still refer only to their original registration.
DO $$
DECLARE original uuid; pending uuid; current_id uuid;
BEGIN
    original:=pg_temp.issue(1,pg_temp.review(1,1,1),gen_random_uuid(),2);
    pending:=pg_temp.review(1,1,3);
    PERFORM pg_temp.check_that(pg_temp.inspect(1,original,4) AND pending IS NOT NULL,'initial review');
    UPDATE projects.repositories SET updated_at=now();
    PERFORM pg_temp.check_that(pg_temp.inspect(1,original,5),'ordinary sync');
    UPDATE projects.repositories SET fork=true;
    PERFORM pg_temp.check_that(pg_temp.review(1,1,5) IS NULL,'fork');
    UPDATE projects.repositories SET fork=false;
    PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,original,5),'returned repository');
    original:=pg_temp.issue(1,pg_temp.review(1,1,5),gen_random_uuid(),5);
    pending:=pg_temp.review(1,1,5);
    PERFORM pg_temp.check_that(pg_temp.inspect(1,original,5) AND pending IS NOT NULL,'public repository');
    UPDATE sources.accounts SET paused_at=now();
    PERFORM pg_temp.check_that(pg_temp.review(1,1,5) IS NULL,'paused account');
    PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,original,5),'paused inspection');
    UPDATE sources.accounts SET paused_at=NULL;
    PERFORM pg_temp.check_that(pg_temp.issue(1,pending,gen_random_uuid(),5) IS NULL,'resumed account');
    original:=pg_temp.issue(1,pg_temp.review(1,1,5),gen_random_uuid(),5);
    pending:=pg_temp.review(1,1,5);
    PERFORM pg_temp.check_that(pg_temp.inspect(1,original,5) AND pending IS NOT NULL,'resumed review');
    UPDATE staging_lab.service SET registration=gen_random_uuid() WHERE slot=1;
    UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);
    PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,original,6),'previous registration');
    PERFORM pg_temp.check_that(pg_temp.issue(1,pending,gen_random_uuid(),6) IS NULL,'old proposal');
    current_id:=pg_temp.issue(1,pg_temp.review(1,1,7),gen_random_uuid(),8);
    PERFORM pg_temp.check_that(pg_temp.inspect(1,current_id,9),'fresh registration');

    -- An administrator has fenced the restore and issued a fresh recovery epoch.
    UPDATE staging_lab.identity SET epoch=gen_random_uuid();
    UPDATE pg_temp.recovery SET epoch=(SELECT epoch FROM staging_lab.identity);
    PERFORM pg_temp.check_that(NOT pg_temp.inspect(1,current_id,10),'retired epoch');
    pending:=pg_temp.review(1,1,11);
    PERFORM pg_temp.check_that(pending IS NOT NULL,'reopened epoch');
    DELETE FROM projects.projects WHERE slug='demo';
    INSERT INTO projects.projects(id,slug,name,created_at) VALUES(gen_random_uuid(),'demo','Demo',now());
    UPDATE pg_temp.recovery SET stamp=(SELECT fingerprint FROM staging_lab.seal);
    PERFORM pg_temp.check_that(pg_temp.issue(1,pending,gen_random_uuid(),12) IS NULL,'old project');
    PERFORM pg_temp.check_that(pg_temp.review(1,1,13) IS NULL,'same slug, different project');
END $$;
