-- Grok as a third source of the agent usage (K2 1020-1039; AU-20; K8 Section 4
-- `agentUsage.sessionDays[].source`).
--
-- The daemon reads the use of tokens of each Grok session as T3 Code reads it, and sends it with
-- the source `grok`. The checks of the source of `sessions` (migration 1020) and of `accounts`
-- (migration 1021) take `grok` beside `claude_code` and `codex`. No daemon sends an account of
-- Grok yet (the limits of a Grok plan wait for OD-E38), but one source rule keeps the two
-- tables alike.
--
-- A wider check changes no row. PostgreSQL checks the existing rows against the new check, which
-- they keep, so the migration is cheap on a large database (DB-010). Privileges do not change.

alter table agent_usage.sessions
    drop constraint sessions_source_check,
    add constraint sessions_source_check check (source in ('claude_code', 'codex', 'grok'));

alter table agent_usage.accounts
    drop constraint accounts_source_check,
    add constraint accounts_source_check check (source in ('claude_code', 'codex', 'grok'));
