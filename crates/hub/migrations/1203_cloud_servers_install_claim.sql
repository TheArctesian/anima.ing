-- The install codes of a server in an own cloud account (K2 1200; CVM-030, CVM-033).
--
-- `servers.install_claims` has the SHA-256 of the claim in each install code that the hub made for
-- the server. The device that used one of them is the server; its name alone does not say so. All
-- are kept, because the server can use a code while a person asks for the next. The migration only
-- adds.

alter table cloud_servers.servers
    add column install_claims bytea[] not null default '{}';
