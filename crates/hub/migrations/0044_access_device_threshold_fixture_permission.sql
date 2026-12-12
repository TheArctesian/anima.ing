-- The marker alone confers no resource access. Preserve the exact H89 and earlier permissions.
ALTER TABLE access.api_tokens
    DROP CONSTRAINT api_tokens_permissions_check,
    ADD CONSTRAINT api_tokens_permissions_check CHECK (permissions <@ ARRAY[
        'DEVICE_POLICY', 'DEVICE_LEASE', 'HOSTING_REQUEST', 'HOSTING_DOMAIN_REQUEST',
        'HOSTING_ROUTE_REQUEST', 'HOSTING_ROUTE_REMOVAL_REQUEST', 'CATALOGUE_OVERRIDE_REQUEST',
        'APPLICATION_HISTORY', 'APPLICATION_CONFIGURATION', 'DEVICE_THRESHOLD_REQUEST'
    ]::text[]);

CREATE TABLE access.device_threshold_grants (
    credential_id uuid PRIMARY KEY REFERENCES access.api_tokens(id) ON DELETE CASCADE,
    operator_id uuid NOT NULL REFERENCES access.operators(id) ON DELETE CASCADE,
    device_id uuid NOT NULL,
    profile_generation uuid NOT NULL,
    expires_at timestamptz NOT NULL
);
