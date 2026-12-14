-- The ACME account of this hub and the records of its challenges (range 1060-1079; Section 12.5 of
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

-- The records of challenges `DNS-01` that the hub wrote and has not removed yet.
-- A row is written as soon as the zone gives the identifier of the record and deleted when the
-- zone removed it, so a restart of the hub during an order keeps it, and the next order removes it.
-- `zone`: the domain of the zone that holds the record; `record_id`: its identifier in that zone.
create table routes.acme_challenge_record (
    zone text not null,
    record_id text not null,
    created_at timestamptz not null default now(),
    primary key (zone, record_id)
);
