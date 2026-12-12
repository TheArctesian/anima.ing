create schema hosting;

create table hosting.requests (
    id uuid primary key,
    operator_id uuid not null references access.operators(id) on delete cascade,
    requester_id uuid not null references access.api_tokens(id) on delete cascade,
    action text not null check (action in ('catalogue_install')),
    intent jsonb not null check (jsonb_typeof(intent) = 'object' and octet_length(intent::text) <= 2048),
    digest bytea not null check (octet_length(digest) = 32),
    revision integer not null check (revision >= 1),
    queued_job_id uuid unique,
    application_id uuid,
    approved_by uuid,
    approved_at timestamptz,
    created_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > created_at),
    check (
      (queued_job_id is null and application_id is null and approved_by is null and approved_at is null)
      or
      (queued_job_id is not null and application_id is not null and approved_by is not null
        and approved_at is not null and approved_at >= created_at and approved_at < expires_at)
    )
);

create index hosting_requests_by_expiry on hosting.requests(expires_at);
