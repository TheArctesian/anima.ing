-- The Compose file of a managed application from a repository of a project (task H23, HOST-039,
-- R-214). One row for each application. The file text is never kept: only where it is and the
-- commit that was read. The environment file is the operator's, sealed by the vault.
create table projects.application_sources (
    application_id uuid        primary key,
    device_id      uuid        not null references devices.devices (id) on delete cascade,
    repository_id  uuid        not null references projects.repositories (id) on delete cascade,
    path           text        not null check (length(path) between 1 and 1024),
    -- The branch that was given; null when a commit was given.
    branch         text        null check (length(branch) between 1 and 255),
    follow         text        not null default 'pinned'
                               check (follow in ('pinned', 'review', 'auto')),
    -- The commit of the last apply that was queued from this source.
    commit_sha     text        not null check (commit_sha ~ '^[0-9a-f]{40}$'),
    -- The names of the variables that the file at commit_sha refers to (names only).
    variables      text[]      not null default '{}',
    pending_sha    text        null check (pending_sha ~ '^[0-9a-f]{40}$'),
    held           text        null
                               check (held in ('rules_refused', 'new_variable', 'history_rewritten')),
    checked_at     timestamptz null,
    problem        text        null check (length(problem) <= 200),
    environment    bytea       null check (octet_length(environment) between 1 and 66048),
    pull           boolean     not null default true,
    keep_previous  boolean     not null default true,
    updated_at     timestamptz not null,
    check (follow = 'pinned' or branch is not null),
    check (held is null or pending_sha is not null)
);

create index application_sources_followed on projects.application_sources (checked_at nulls first)
    where follow <> 'pinned';
