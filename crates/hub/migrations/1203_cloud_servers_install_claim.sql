-- The install code of a server in an own cloud account (K2 1200; CVM-030, CVM-033).
--
-- `servers.claim_sha256` is the SHA-256 of the claim in the newest install code of the server, and
-- null while it has none. The device that used that claim is the server; its name alone does not
-- say so. The migration only adds.

alter table cloud_servers.servers
    add column claim_sha256 bytea null check (octet_length(claim_sha256) = 32);
