-- TH208 (R-NEW-codev6h, OD-THR148 A): an import is a mark on one session reference, kept when the
-- node no longer lists the session; and a start through the hub may continue an imported session
-- (OD-THR149 A) or come from a token with no person present (OD-THR150 B). No column holds a
-- prompt, a title or any content of a session (LOG-007, THR-287).

alter table agent_threads.session_references
    add column imported_at timestamptz,
    add column listed boolean not null default true,
    add constraint session_references_unlisted_are_imported
        check (listed or imported_at is not null);

create index session_references_imported
    on agent_threads.session_references (device_id) where imported_at is not null;

alter table agent_threads.launches
    add column session text check (session ~ '^[0-9A-Za-z_-]{1,64}$'),
    add column unattended boolean not null default false;
