-- The limits of an own cloud account and the end of a server in it (K2 1200; CVM-031, CVM-032).
--
-- `accounts.currency` is the ISO code of the prices of the account, and '' until the hub read
-- them. `monthly_limit` is in that currency; `most_servers` is a number of servers. Null is no
-- limit.
--
-- `servers.monthly` is the price of a month at the order, before tax, and null when the provider
-- did not say it. `delete_at` and `idle_minutes` are when the hub deletes the server by itself;
-- `end_set_at` is when a person or an agent chose that. `end_fault` is why the last try to delete
-- it did not succeed, at `end_tried_at`.
--
-- `billed`: a deleted server for the rest of the hour that its provider bills, so that a row of
-- short servers cannot pass the monthly limit. The migration only adds.

alter table cloud_servers.accounts
    add column currency text not null default '' check (currency ~ '^([A-Z]{3})?$'),
    add column monthly_limit double precision null
        check (monthly_limit > 0 and monthly_limit <= 1000000),
    add column most_servers integer null default 10 check (most_servers between 1 and 1000);

alter table cloud_servers.servers
    add column monthly double precision null check (monthly >= 0),
    add column delete_at timestamptz null,
    add column idle_minutes integer null check (idle_minutes between 30 and 4320),
    add column end_set_at timestamptz null,
    add column end_fault text null,
    add column end_tried_at timestamptz null;

create table cloud_servers.billed (
    server_id uuid primary key,
    account_id uuid not null references cloud_servers.accounts (id) on delete cascade,
    monthly double precision not null check (monthly >= 0),
    until timestamptz not null
);

create index billed_account on cloud_servers.billed (account_id);
