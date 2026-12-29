-- TH61 on each client: a settle or a snooze reaches each device through the hub, and a thread of
-- Grok is listed beside Claude Code and Codex (K8 Sections 4.1 and 8.2).
--
-- `marks` holds the five times of K8 `marks`. `marks_asked_at` is set while a mark that a client
-- made here waits for the device of the thread. `prompted_at` is null until a prompt is known; the
-- thread then counts from its start.
--
-- The wider check changes no row. The launches, the session references and the bots keep their own
-- checks: the hub starts no thread of Grok.
alter table agent_threads.summaries
    drop constraint summaries_program_check,
    add constraint summaries_program_check check (program in ('claude_code', 'codex', 'grok')),
    add column prompted_at timestamptz,
    add column marks jsonb not null default '{}' check (jsonb_typeof(marks) = 'object'),
    add column marks_asked_at timestamptz;

create index summaries_marks_asked_idx on agent_threads.summaries (device_id)
    where marks_asked_at is not null;
