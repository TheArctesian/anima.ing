-- Servers that a person imported from an own cloud account (K2 1200; CVM-033).
--
-- `servers.imported_as` is the name of the server at the provider when a person imported it, and
-- null for a server that Anima made, whose `name` is its name there too. One server is imported
-- once in an account. The migration only adds.

alter table cloud_servers.servers
    add column imported_as text null;

create unique index servers_imported on cloud_servers.servers (account_id, provider_id)
    where imported_as is not null;
