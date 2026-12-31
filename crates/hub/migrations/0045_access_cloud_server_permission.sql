-- `CLOUD_SERVERS`: a key may list, create and delete servers in the connected cloud accounts
-- (CVM-030). It may not connect an account. The values of 0044 stay.
ALTER TABLE access.api_tokens
    DROP CONSTRAINT api_tokens_permissions_check,
    ADD CONSTRAINT api_tokens_permissions_check CHECK (permissions <@ ARRAY[
        'DEVICE_POLICY', 'DEVICE_LEASE', 'HOSTING_REQUEST', 'HOSTING_DOMAIN_REQUEST',
        'HOSTING_ROUTE_REQUEST', 'HOSTING_ROUTE_REMOVAL_REQUEST', 'CATALOGUE_OVERRIDE_REQUEST',
        'APPLICATION_HISTORY', 'APPLICATION_CONFIGURATION', 'DEVICE_THRESHOLD_REQUEST',
        'CLOUD_SERVERS'
    ]::text[]);
