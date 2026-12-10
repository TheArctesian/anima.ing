-- One row for each account of a device, not one for each source (K2 1020-1039;
-- R-NEW-accountprofiles, OD-E36; K8 Section 4 `agentUsage.accounts`).
--
-- A program on a device can have more than one account profile (AU-16), so a device reports one
-- account for each profile: the key of `accounts` becomes (device_id, source, key), and
-- `account_limits` gets the key of its account. Each existing row keeps its account: the key of
-- each limit is filled from its account before the constraints change.
--
-- The tables hold one row for each device, source and window, so the update and the new
-- constraints are cheap on a large database (DB-010). Privileges are those of migration 1021's
-- tables.

alter table agent_usage.account_limits
    drop constraint account_limits_account_fkey,
    drop constraint account_limits_pkey,
    add column key text;

update agent_usage.account_limits as limits
set key = accounts.key
from agent_usage.accounts as accounts
where accounts.device_id = limits.device_id and accounts.source = limits.source;

-- A limit with no account cannot exist (the old foreign key), so no row stays without a key.
alter table agent_usage.account_limits alter column key set not null;

alter table agent_usage.accounts
    drop constraint accounts_pkey,
    add constraint accounts_pkey primary key (device_id, source, key);

alter table agent_usage.account_limits
    add constraint account_limits_pkey primary key (device_id, source, key, window_name),
    add constraint account_limits_account_fkey foreign key (device_id, source, key)
        references agent_usage.accounts (device_id, source, key) on delete cascade;
