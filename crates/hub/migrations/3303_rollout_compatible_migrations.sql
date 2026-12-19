-- ROL-070 (CON-001, K2 3303): the migrations of each release that obey ROL-034. From this release
-- on, `anima-hub migrate` names each of its own migrations in this table, with its checksum,
-- except the exceptions of ROL-036. The `migrate` of an older release keeps a ledger row that it
-- does not hold only when this table names it with the same checksum.
--
-- Only the owner role reads and writes it, as the ledger `public._sqlx_migrations` beside it: a
-- name lets an older migrate keep a row, so the hub login must not write one. The migration only
-- adds (ROL-034) and takes only short locks (ROL-069).
create table public.anima_compatible_migrations (
    version bigint primary key,
    checksum bytea not null,
    -- The release version of the program that named it (ANIMA_VERSION); null for a build with no
    -- release version.
    release text null check (release is null or length(release) between 1 and 64)
);

revoke all on table public.anima_compatible_migrations from anima_runtime;
revoke all on table public.anima_compatible_migrations from public;
