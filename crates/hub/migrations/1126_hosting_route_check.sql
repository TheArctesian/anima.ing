-- H111. Every change to the registered route or its proof invalidates older observations.
alter table routes.route add column proof_generation bigint not null default 0
    check (proof_generation >= 0);

create function routes.advance_proof_generation() returns trigger language plpgsql as $$
begin
    new.proof_generation := old.proof_generation + 1;
    return new;
end;
$$;

create trigger advance_proof_generation before update of
    name, application_id, device_id, port, address, kind, access, listen_port, protocol,
    redirect_to, token, proof, failed_reads, checked_at, created_at
    on routes.route for each row execute function routes.advance_proof_generation();

create table hosting.route_checks (
    id uuid primary key,
    operator_id uuid not null references access.operators (id) on delete cascade,
    requester_id uuid not null references access.api_tokens (id) on delete cascade,
    route_id uuid not null references routes.route (id) on delete cascade,
    revision integer not null default 1 check (revision > 0),
    intent jsonb not null,
    fingerprint bytea not null check (octet_length(fingerprint) = 32),
    created_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > created_at),
    attempt_id uuid unique,
    reviewer_id uuid,
    attempt_deadline timestamptz,
    terminal_at timestamptz,
    receipt jsonb,
    check (num_nonnulls(attempt_id, reviewer_id, attempt_deadline) in (0, 3)),
    check (terminal_at is null or (attempt_id is not null and terminal_at < attempt_deadline)),
    check (receipt is null or terminal_at is not null)
);

create index hosting_route_checks_operator on hosting.route_checks (operator_id, expires_at);
create index hosting_route_checks_requester on hosting.route_checks (requester_id);
create index hosting_route_checks_route on hosting.route_checks (route_id);
