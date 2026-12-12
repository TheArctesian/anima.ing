create schema hosting_domains;

create table hosting_domains.requests (
    id uuid primary key,
    operator_id uuid not null references access.operators(id) on delete cascade,
    requester_id uuid references access.api_tokens(id) on delete set null,
    proposed_zone text check (proposed_zone ~ '^[a-z0-9][a-z0-9.-]{0,251}[a-z0-9]$'),
    zone text check (zone ~ '^[a-z0-9][a-z0-9.-]{0,251}[a-z0-9]$'),
    created_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > created_at),
    selected_at timestamptz check (selected_at >= created_at and selected_at < expires_at),
    check ((zone is null) = (selected_at is null)),
    check (zone is null or proposed_zone is null or zone = proposed_zone)
);

create index hosting_domain_requests_by_operator
    on hosting_domains.requests (operator_id, created_at desc, id);
