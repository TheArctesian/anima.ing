create table hosting_domains.ingress_requests (
    id uuid primary key,
    connection_id uuid not null references hosting_domains.requests(id) on delete cascade,
    requester_id uuid references access.api_tokens(id) on delete set null,
    expected_revision integer check (expected_revision > 0),
    mode text not null check (mode = 'manual_dns'),
    target text,
    digest text not null check (digest ~ '^[0-9a-f]{64}$'),
    created_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > created_at),
    confirmed_revision integer,
    confirmed_at timestamptz check (confirmed_at >= created_at and confirmed_at < expires_at),
    check ((confirmed_revision is null) = (confirmed_at is null)),
    check (confirmed_revision is null or confirmed_revision = coalesce(expected_revision, 0) + 1)
);

create unique index hosting_domain_ingress_revisions
    on hosting_domains.ingress_requests (connection_id, confirmed_revision desc)
    where confirmed_revision is not null;

create index hosting_domain_ingress_pending
    on hosting_domains.ingress_requests (connection_id, expires_at)
    where confirmed_revision is null;
