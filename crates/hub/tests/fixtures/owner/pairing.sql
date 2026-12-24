-- A2g. One synthetic self-hosted Hub/device. Its owner, clock, epoch and daemon
-- generation are test inputs. Never grant this schema to the application role.
CREATE SCHEMA pairing_lab;
REVOKE ALL ON SCHEMA pairing_lab FROM anima_runtime;

CREATE TABLE pairing_lab.subject (
    singleton boolean PRIMARY KEY DEFAULT true CHECK(singleton),
    hub uuid NOT NULL DEFAULT gen_random_uuid(),
    device uuid NOT NULL DEFAULT gen_random_uuid(),
    enrollment uuid NOT NULL DEFAULT gen_random_uuid(),
    epoch uuid NOT NULL DEFAULT gen_random_uuid(),
    generation integer NOT NULL DEFAULT 0 CHECK(generation >= 0),
    eligible boolean NOT NULL DEFAULT true,
    tick integer NOT NULL DEFAULT 0
);
INSERT INTO pairing_lab.subject DEFAULT VALUES;

-- A local loss of certainty fences the previous epoch even if eligibility
-- later returns. Restoring all state silently is outside this lab's model.
CREATE FUNCTION pairing_lab.fence() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.eligible AND NOT NEW.eligible THEN NEW.epoch := gen_random_uuid(); END IF;
    RETURN NEW;
END $$;
CREATE TRIGGER hold BEFORE UPDATE OF eligible ON pairing_lab.subject
FOR EACH ROW EXECUTE FUNCTION pairing_lab.fence();

CREATE TABLE pairing_lab.challenge (
    operation uuid PRIMARY KEY,
    digest bytea NOT NULL UNIQUE CHECK(octet_length(digest)=32)
);

-- A decision is also the receipt for the consumed operation.
CREATE TABLE pairing_lab.decision (
    generation integer PRIMARY KEY CHECK(generation > 0),
    operation uuid NOT NULL UNIQUE REFERENCES pairing_lab.challenge,
    hub uuid NOT NULL,
    device uuid NOT NULL,
    enrollment uuid NOT NULL,
    epoch uuid NOT NULL,
    owner bytea NOT NULL UNIQUE CHECK(octet_length(owner)=32)
);

CREATE TABLE pairing_lab.withdrawal (
    generation integer PRIMARY KEY REFERENCES pairing_lab.decision,
    operation uuid UNIQUE NOT NULL REFERENCES pairing_lab.challenge
);

-- Opaque build attempts stand in for a trusted source request. Every readiness
-- check compares the current owner and enrollment, even after a lost reply.
CREATE TABLE pairing_lab.build (
    request uuid PRIMARY KEY,
    job uuid NOT NULL,
    attempt integer NOT NULL CHECK(attempt > 0),
    generation integer NOT NULL REFERENCES pairing_lab.decision,
    UNIQUE(job, attempt)
);
CREATE VIEW pairing_lab.current_owner AS
SELECT d.*
FROM pairing_lab.subject s JOIN pairing_lab.decision d
USING(hub, device, enrollment, epoch, generation)
WHERE s.eligible AND NOT EXISTS (SELECT FROM pairing_lab.withdrawal w WHERE w.generation=s.generation);
CREATE VIEW pairing_lab.ready AS
SELECT b.* FROM pairing_lab.build b JOIN pairing_lab.current_owner USING(generation);
