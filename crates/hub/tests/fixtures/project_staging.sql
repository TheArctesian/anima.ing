-- A2t disposable Hub fixture. Neither table belongs to the ordinary migration ledger.
-- Current project ownership and selection are supplied independently of the reviewed revision.
CREATE TABLE projects.staging_scope (
    project uuid NOT NULL REFERENCES projects.projects(id) ON DELETE CASCADE,
    service uuid NOT NULL,
    owner uuid NOT NULL REFERENCES access.operators(id) ON DELETE CASCADE,
    application uuid NOT NULL,
    device uuid NOT NULL,
    eligible boolean NOT NULL,
    settled boolean NOT NULL,
    PRIMARY KEY (project, service)
);
CREATE TABLE projects.staging_reviews (
    review uuid PRIMARY KEY,
    binding uuid NOT NULL,
    revision integer NOT NULL CHECK (revision > 0),
    project uuid NOT NULL REFERENCES projects.projects(id) ON DELETE CASCADE,
    service uuid NOT NULL,
    owner uuid NOT NULL REFERENCES access.operators(id) ON DELETE CASCADE,
    environment text NOT NULL CHECK (environment='staging'),
    application uuid NOT NULL,
    device uuid NOT NULL,
    installation uuid NOT NULL,
    enrollment uuid NOT NULL,
    current_review boolean NOT NULL,
    UNIQUE (binding, revision)
);
CREATE UNIQUE INDEX staging_current_binding ON projects.staging_reviews (binding) WHERE current_review;
CREATE UNIQUE INDEX staging_current_service ON projects.staging_reviews (project,service) WHERE current_review;
REVOKE ALL ON projects.staging_reviews, projects.staging_scope FROM anima_runtime;
GRANT SELECT ON projects.staging_reviews, projects.staging_scope TO anima_runtime;

INSERT INTO extensions.switches VALUES ('projects', true, '2029-01-01', 'fixture');
INSERT INTO access.operators (id,username,password_hash,created_at)
VALUES ('00000000-0000-0000-0000-000000000001','synthetic','not-a-password','2029-01-01');
INSERT INTO access.api_tokens (id,operator_id,token_hash,scope,kind,created_at,expires_at,parent_id,computer)
SELECT token::uuid, '00000000-0000-0000-0000-000000000001', decode(repeat(octet,32),'hex'),
       'write', kind, '2029-01-01', '2031-01-01', parent::uuid, computer
FROM (VALUES
 ('00000000-0000-0000-0000-000000000002','02','browser',NULL,NULL),
 ('00000000-0000-0000-0000-000000000003','03','login',NULL,NULL),
 ('00000000-0000-0000-0000-000000000004','04','command_line','00000000-0000-0000-0000-000000000003','synthetic'),
 ('00000000-0000-0000-0000-000000000005','05','command_line',NULL,'standalone')
) AS auth(token,octet,kind,parent,computer);
INSERT INTO projects.projects(id,slug,name,created_at)
VALUES ('00000000-0000-0000-0000-000000000006','demo','Demo','2029-01-01');
INSERT INTO projects.staging_scope VALUES (
    '00000000-0000-0000-0000-000000000006', '00000000-0000-0000-0000-000000000007',
    '00000000-0000-0000-0000-000000000001','00000000-0000-0000-0000-000000000008',
    '0190a000-0000-7000-8002-000000000002',true,true);
INSERT INTO jobs.application_machines (application_id,device_id,history_known,history_installed,history_generation)
SELECT application,device,true,true,'00000000-0000-0000-0000-000000000009' FROM projects.staging_scope;
INSERT INTO metrics.daemons (device_id,token_sha256,expires_at,threshold_enrollment_generation)
SELECT device,decode(repeat('11',32),'hex'),'2031-01-01','00000000-0000-0000-0000-00000000000a'
FROM projects.staging_scope;
INSERT INTO projects.staging_reviews
SELECT '00000000-0000-0000-0000-00000000000b','00000000-0000-0000-0000-00000000000c',1,
       project,service,owner,'staging',application,device,
       '00000000-0000-0000-0000-000000000009','00000000-0000-0000-0000-00000000000a',true
FROM projects.staging_scope;
