-- The wrong codes that a person gave for decisions that ask for a new code (HOST-076), counted for
-- the person and not for the sign-in: `new_code_failures` since the last right one, and the time
-- until which no code is taken after the fifth. The migration only adds.
ALTER TABLE access.operators
    ADD COLUMN new_code_failures smallint NOT NULL DEFAULT 0 CHECK (new_code_failures >= 0),
    ADD COLUMN new_codes_closed_until timestamptz NULL;
