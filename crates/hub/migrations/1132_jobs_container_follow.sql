-- H92 retains only the receipt and exact request tuple.
create table jobs.container_follows (
    id uuid primary key,
    operator_id uuid not null references access.operators(id) on delete cascade,
    requester_id uuid not null,
    parent_id uuid,
    request_id uuid not null,
    device_id uuid not null references devices.devices(id) on delete cascade,
    container text not null check (container ~ '^[a-f0-9]{64}$'),
    tail smallint not null check (tail between 0 and 1000),
    created_at timestamptz not null,
    expires_at timestamptz not null,
    claimed_at timestamptz,
    ended_at timestamptz,
    reason text check (reason in ('stopped', 'expired', 'holder_lost', 'target_lost',
      'source_reset', 'unavailable')),
    check (expires_at = created_at + interval '900 seconds'),
    check ((ended_at is null) = (reason is null)),
    unique (requester_id, request_id)
);
create index container_follow_dispatch on jobs.container_follows(device_id, created_at)
    where claimed_at is null and ended_at is null;
create index container_follow_retention on jobs.container_follows(expires_at);
