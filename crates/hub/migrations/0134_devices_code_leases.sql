-- TH138: authoritative lease state, request receipts and enrolled-phone eligibility.
-- The owning account row is the lock shared by lease changes and K10 work admission/reporting.
create table devices.device_lease_books (
    account_id uuid primary key references access.operators (id) on delete cascade,
    state jsonb null check (state is null or jsonb_typeof(state) = 'object'),
    sweep_at timestamptz null,
    reclaim_pending boolean not null default false
);
create index device_lease_due on devices.device_lease_books (sweep_at) where sweep_at is not null;
create index device_lease_reclaim on devices.device_lease_books (account_id) where reclaim_pending;

create table devices.device_lease_audit (
    id bigint generated always as identity primary key,
    account_id uuid not null references access.operators (id) on delete cascade,
    lease_id uuid not null,
    at timestamptz not null,
    event jsonb not null check (jsonb_typeof(event) = 'object')
);
create index device_lease_audit_scope on devices.device_lease_audit (account_id, lease_id, id);
revoke update, delete on devices.device_lease_audit from anima_runtime;

-- A claimed operation has an immutable request fingerprint and retains only its delivery result.
create table devices.device_lease_input_receipts (
    account_id uuid not null references access.operators (id) on delete cascade,
    token_id uuid not null,
    lease_id uuid not null,
    generation integer not null check (generation > 0),
    operation_id uuid not null,
    fingerprint bytea not null check (octet_length(fingerprint) = 32),
    result text not null check (result in ('pending', 'sent', 'possibly_sent', 'not_sent')),
    expires_at timestamptz not null,
    primary key (account_id, token_id, lease_id, generation, operation_id)
);
create index device_lease_input_expiry on devices.device_lease_input_receipts (expires_at);
