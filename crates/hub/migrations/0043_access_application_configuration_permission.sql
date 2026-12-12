-- H89 is a distinct opted-in read. Existing keys and all earlier permission values remain valid.
alter table access.api_tokens
    drop constraint api_tokens_permissions_check,
    add constraint api_tokens_permissions_check
        check (permissions <@ array[
            'DEVICE_POLICY', 'DEVICE_LEASE', 'HOSTING_REQUEST', 'HOSTING_DOMAIN_REQUEST',
            'HOSTING_ROUTE_REQUEST', 'HOSTING_ROUTE_REMOVAL_REQUEST', 'CATALOGUE_OVERRIDE_REQUEST',
            'APPLICATION_HISTORY', 'APPLICATION_CONFIGURATION'
        ]::text[]);
