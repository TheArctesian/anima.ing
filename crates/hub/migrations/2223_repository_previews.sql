-- The hub's copy of the custom social preview of a repository (PRO-074, task PL4,
-- R-NEW-socialpreview). Only a custom preview is kept, never the image that GitHub makes, and
-- never the address it came from: that address can hold a token of a private repository. The
-- row goes with its repository, and the sync deletes it when the owner removes the preview or
-- the repository is left out.
create table projects.repository_previews (
    repository_id uuid        primary key
                              references projects.repositories (id) on delete cascade,
    media_type    text        not null
                              check (media_type in ('image/png', 'image/jpeg', 'image/gif', 'image/webp')),
    bytes         bytea       not null check (octet_length(bytes) between 1 and 1048576),
    sha256        bytea       not null check (octet_length(sha256) = 32),
    fetched_at    timestamptz not null
);
