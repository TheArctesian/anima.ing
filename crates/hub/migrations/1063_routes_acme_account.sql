-- The ACME account of this hub (range 1060-1079; Section 12.5 of
-- docs/proposals/hosted-applications-stage-2.md, OD-HOST-44, task H22): one account for each hub
-- and each directory, held by the hub. The key is sealed as the other secrets of the hub.
--
-- `account_url`: the address of the account at the authority, empty until it is registered.
-- `last_attempt_at`: the time of the last registration; the hub registers at most once each hour.
create table routes.acme_account (
    directory_url text primary key,
    sealed_key bytea not null,
    account_url text,
    registered_at timestamptz,
    last_attempt_at timestamptz,
    created_at timestamptz not null
);
