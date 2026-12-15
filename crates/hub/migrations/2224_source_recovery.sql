-- Public source identity only. This cannot authorize private checkout.
ALTER TABLE jobs.source_build_submissions
    ADD COLUMN public_account uuid,
    ADD COLUMN public_repository text CHECK (public_repository ~ '^[1-9][0-9]{0,19}$'),
    ADD CHECK ((public_account IS NULL) = (public_repository IS NULL)),
    ADD CHECK (public_account IS NULL OR checkout_account IS NULL);
