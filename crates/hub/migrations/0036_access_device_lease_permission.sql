-- R-724 and TH140 add an opt-in device lease permission to write API keys.
alter table access.api_tokens
    drop constraint api_tokens_permissions_check,
    add constraint api_tokens_permissions_check
        check (permissions <@ array['DEVICE_POLICY', 'DEVICE_LEASE']::text[]);
