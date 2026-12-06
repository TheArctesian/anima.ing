-- The permissions of an API key (R-335 (5), compute plan task L1-5b, CAP-010, D-23). A key may
-- hold a named permission that its scope does not give. The one value now is `DEVICE_POLICY`: the
-- key may call `setDevicePolicy`. Only a person who is signed in grants it, when making the
-- key (`createApiKey`); no call changes it later. Only a key with the scope `write` may hold one.
-- A key and a token that were made before this migration have none.

alter table access.api_tokens
    add column permissions text[] not null default '{}'
        check (permissions <@ array['DEVICE_POLICY']::text[]);

alter table access.api_tokens
    add constraint api_tokens_permissions_write_keys
        check (permissions = '{}' or (kind = 'api_key' and scope = 'write'));

-- No grants here: anima_runtime gets its table privileges from the default privileges that
-- migration 0001 sets for the owner role (R-016, K2 "Roles").
