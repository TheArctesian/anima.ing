-- A2n. Only the disposable owner role can reach staging_lab. The coordinator
-- supplies the trusted self-hosted operator and a supervised recovery epoch.
INSERT INTO extensions.switches VALUES ('projects',true,now(),'fixture');
INSERT INTO access.operators(id,username,password_hash,created_at)
VALUES ('00000000-0000-0000-0000-000000000001','fixture','unused','2029-01-01');
INSERT INTO access.api_tokens(id,operator_id,token_hash,scope,kind,created_at,expires_at)
SELECT lpad(n::text,32,'0')::uuid,'00000000-0000-0000-0000-000000000001',
       decode(repeat(lpad(n::text,2,'0'),32),'hex'),'write','browser','2029-01-01','2031-01-01'
FROM generate_series(2,3) n;
INSERT INTO access.permitted_networks(id,cidr,label) VALUES(gen_random_uuid(),'192.0.2.0/24','fixture');

CREATE TABLE staging_lab.authority (
    singleton boolean PRIMARY KEY CHECK(singleton),
    reviewer uuid NOT NULL REFERENCES access.operators,
    epoch uuid NOT NULL, held boolean NOT NULL
);
INSERT INTO staging_lab.authority VALUES(true,'00000000-0000-0000-0000-000000000001',gen_random_uuid(),false);

-- Reopening a hold, even for the same person, cannot revive old approvals.
CREATE FUNCTION staging_lab.retire_registration_epoch() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.reviewer<>NEW.reviewer OR OLD.held<>NEW.held THEN
        NEW.epoch := gen_random_uuid();
    END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER retire_epoch BEFORE UPDATE ON staging_lab.authority
FOR EACH ROW EXECUTE FUNCTION staging_lab.retire_registration_epoch();

-- Preserve attempts even when the service or its receipt is missing.
CREATE TABLE staging_lab.proposal (
    attempt uuid PRIMARY KEY, service uuid UNIQUE NOT NULL DEFAULT gen_random_uuid(),
    project uuid NOT NULL, repository uuid NOT NULL, name text NOT NULL,
    reviewer uuid NOT NULL, browser uuid NOT NULL, evidence bytea NOT NULL,
    previewed timestamptz NOT NULL, confirmation uuid UNIQUE, confirmed timestamptz,
    CHECK ((confirmation IS NULL)=(confirmed IS NULL))
);
CREATE UNIQUE INDEX spent_name ON staging_lab.proposal(project,name) WHERE confirmation IS NOT NULL;
CREATE TABLE staging_lab.registered (
    service uuid PRIMARY KEY REFERENCES staging_lab.proposal(service),
    project uuid NOT NULL, repository uuid NOT NULL, name text NOT NULL,
    UNIQUE(project,name)
);
CREATE TABLE staging_lab.receipt (
    attempt uuid PRIMARY KEY REFERENCES staging_lab.proposal,
    service uuid UNIQUE NOT NULL REFERENCES staging_lab.registered,
    confirmation uuid UNIQUE NOT NULL,
    confirmed timestamptz NOT NULL
);

-- There is no retirement path. A lost service does not release its name.
CREATE VIEW staging_lab.reserved_names AS
SELECT project,name FROM staging_lab.registered
UNION ALL
SELECT project,name FROM staging_lab.proposal WHERE confirmation IS NOT NULL;
