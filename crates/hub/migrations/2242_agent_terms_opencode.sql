-- OpenCode has a terms row of its own (BOT-038, TH262), so a person can confirm it on a device.
alter table agent_threads.terms_confirmations
    drop constraint terms_confirmations_program_check,
    add constraint terms_confirmations_program_check
        check (program in ('claude_code', 'codex', 'grok', 'copilot', 'opencode'));
