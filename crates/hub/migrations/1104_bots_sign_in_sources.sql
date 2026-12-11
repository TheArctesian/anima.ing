-- The sign-in state that each node reports for its agent programs (range 1100-1119; K8 Section
-- 14.2, task TH205 of docs/proposals/agent-threads.md; approved draft
-- contracts/agent-sign-in-copy.md, R-770). The hub writes the list in the push transaction; only
-- a strictly greater revision replaces the stored list of a device. `agentSignInSources` reads
-- it. No row holds an account, an address, a path or a token: the program, the state from the
-- status command of BOT-022 and the switch at the machine only.
-- The device is in a lower range: the rows go with the device (K2 "Cross-domain references").
create table bots.sign_in_reports (
    device_id   uuid        primary key references devices.devices (id) on delete cascade,
    revision    bigint      not null check (revision between 1 and 9007199254740991),
    reported_at timestamptz not null
);

create table bots.sign_in_sources (
    device_id uuid not null references bots.sign_in_reports (device_id) on delete cascade,
    program   text not null check (program in ('claude_code', 'codex')),
    state     text not null check (state in ('signed_in', 'signed_out', 'unknown')),
    copy      text not null check (copy in ('permitted', 'off', 'unsupported')),
    primary key (device_id, program)
);
