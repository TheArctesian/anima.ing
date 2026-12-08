-- TH200: references to the agent sessions of each node (THR-286, THR-287; K8 Section 13.1).
-- The content of a session stays on its node: no column here holds a prompt, a reply, tool
-- text or a path (LOG-007, THR-287).

create table agent_threads.session_lists (
    device_id uuid primary key references devices.devices (id) on delete cascade,
    revision bigint not null check (revision between 1 and 9007199254740991)
);

create table agent_threads.session_references (
    id uuid primary key,
    device_id uuid not null references agent_threads.session_lists (device_id) on delete cascade,
    program text not null check (program in ('claude_code', 'codex')),
    session_id text not null check (session_id ~ '^[0-9A-Za-z_-]{1,64}$'),
    repository text,
    title text not null check (char_length(title) <= 80),
    started_at timestamptz not null,
    activity_at timestamptz not null check (activity_at >= started_at),
    unique (device_id, program, session_id)
);

create index session_references_by_activity
    on agent_threads.session_references (activity_at desc, id desc);
