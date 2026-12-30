-- The one-time terms confirmation of an agent program on a device (BOT-038, THR-233 to THR-235, R-737).
-- No row means "not confirmed". device_id is null for the runner of the hub.
create table agent_threads.terms_confirmations (
    device_id uuid references devices.devices (id) on delete cascade,
    program text not null check (program in ('claude_code', 'codex', 'grok')),
    -- The terms row that the person read; another row asks again.
    revision text not null check (char_length(revision) between 1 and 200),
    confirmed_at timestamptz not null,
    unique nulls not distinct (device_id, program)
);
