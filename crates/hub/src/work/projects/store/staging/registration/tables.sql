-- Shared disposable registration records. No runtime caller.
CREATE TABLE staging_lab.authority (
    singleton boolean PRIMARY KEY CHECK(singleton),
    reviewer uuid NOT NULL REFERENCES access.operators,
    epoch uuid NOT NULL, held boolean NOT NULL
);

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
