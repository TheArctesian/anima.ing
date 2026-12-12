-- H113: store an inert target independently of the route that approval may remove.
create table hosting.route_removal_requests (
    id uuid primary key,
    operator_id uuid not null references access.operators(id) on delete cascade,
    requester_id uuid not null references access.api_tokens(id) on delete cascade,
    route_id uuid not null,
    expected_name text not null check (octet_length(expected_name) between 1 and 253),
    application_id uuid not null,
    device_id uuid not null,
    proposal_digest bytea not null check (octet_length(proposal_digest) = 32),
    revision integer not null check (revision >= 1),
    approved_digest bytea check (octet_length(approved_digest) = 32),
    removed_at timestamptz,
    approved_by uuid,
    created_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > created_at),
    check (
        (removed_at is null and approved_by is null and approved_digest is null)
        or (removed_at is not null and approved_by is not null and approved_digest is not null
            and removed_at >= created_at and removed_at < expires_at)
    )
);

create index hosting_route_removal_by_owner on hosting.route_removal_requests (operator_id, expires_at);
