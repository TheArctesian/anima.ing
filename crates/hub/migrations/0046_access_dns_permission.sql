-- A key with DNS reads the domains and records of the connected DNS accounts and prepares changes
-- of them (HOST-076, D-23). It never approves one. Each earlier marker stays accepted.
ALTER TABLE access.api_tokens
    DROP CONSTRAINT api_tokens_permissions_check,
    ADD CONSTRAINT api_tokens_permissions_check CHECK (permissions <@ ARRAY[
        'DEVICE_POLICY', 'DEVICE_LEASE', 'HOSTING_REQUEST', 'HOSTING_DOMAIN_REQUEST',
        'HOSTING_ROUTE_REQUEST', 'HOSTING_ROUTE_REMOVAL_REQUEST', 'CATALOGUE_OVERRIDE_REQUEST',
        'APPLICATION_HISTORY', 'APPLICATION_CONFIGURATION', 'DEVICE_THRESHOLD_REQUEST',
        'CLOUD_SERVERS', 'DNS'
    ]::text[]);
