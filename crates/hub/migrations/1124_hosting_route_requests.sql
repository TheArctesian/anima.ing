-- H109: pending private route requests and their single committed receipt.
create table hosting.route_requests (
    id uuid primary key,
    operator_id uuid not null references access.operators(id) on delete cascade,
    requester_id uuid not null references access.api_tokens(id) on delete cascade,
    intent jsonb not null check (jsonb_typeof(intent) = 'object' and octet_length(intent::text) <= 4096),
    revision integer not null check (revision >= 1),
    route_id uuid unique,
    approved_at timestamptz,
    approved_by uuid,
    created_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > created_at),
    check (
        (route_id is null and approved_at is null and approved_by is null)
        or (route_id is not null and approved_at is not null and approved_by is not null
            and approved_at >= created_at and approved_at < expires_at)
    )
);

create index hosting_route_requests_by_owner on hosting.route_requests (operator_id, expires_at);
