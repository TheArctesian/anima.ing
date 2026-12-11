-- The handle of the account profile of each account of a device (K2 1020-1039; OD-E37,
-- K8 Section 4 `agentUsage.accounts[].profile`).
--
-- A program on a device can have more than one account profile (AU-16, R-784), and the person
-- gives each a handle. The daemon sends the handle of the profile whose folder the program read,
-- and none for the usual folder of the program. A new report of the device, source and key
-- replaces it; a report with no profile clears it. The handle is chosen by the person: it is in
-- no log line and no diagnostics, and it goes with the row of its account.
--
-- The hub refuses a handle of another form before it writes (K8 Section 4), so the check here
-- is of the length only, as for the address (migration 1022).
--
-- The column is nullable, so the migration changes no row and is cheap on a large database
-- (DB-010). Privileges are those of migration 1021's table.

alter table agent_usage.accounts
    add column profile text,
    add constraint accounts_profile_check check (octet_length(profile) between 1 and 32);
