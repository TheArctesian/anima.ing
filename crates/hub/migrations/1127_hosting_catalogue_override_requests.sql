-- H75: immutable Catalogue proposal, browser admission and exact apply receipt.
create table hosting.catalogue_override_requests (
    id uuid primary key,
    operator_id uuid not null references access.operators(id) on delete cascade,
    requester_id uuid not null references access.api_tokens(id) on delete cascade,
    idempotency_key uuid not null,
    proposal_digest bytea not null check (octet_length(proposal_digest) = 32),
    application_id uuid not null unique,
    device_id uuid not null,
    revision integer not null check (revision = 1),
    intent jsonb not null check (jsonb_typeof(intent) = 'object' and octet_length(intent::text) <= 8192),
    projection jsonb not null check (jsonb_typeof(projection) = 'object' and octet_length(projection::text) <= 16384),
    created_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > created_at),
    queued_job_id uuid unique,
    approved_at timestamptz,
    approved_until timestamptz,
    approved_by uuid,
    unique (operator_id, requester_id, idempotency_key),
    check (
        (queued_job_id is null and approved_at is null and approved_until is null and approved_by is null)
        or (queued_job_id is not null and approved_at is not null and approved_by is not null
            and approved_at >= created_at and approved_at < approved_until and approved_until <= expires_at)
    )
);

create index hosting_catalogue_override_requests_by_owner
    on hosting.catalogue_override_requests (operator_id, expires_at);
