-- When a server in an own cloud account began to wait for a new install code (K2 1200; CVM-030,
-- CVM-033).
--
-- `servers.waits_since` is null for a server that got no second code: its wait began at `created_at`.
-- `created_at` stays, because the billed hours of a server that Anima ordered count from it. The
-- migration only adds.

alter table cloud_servers.servers
    add column waits_since timestamptz null;
