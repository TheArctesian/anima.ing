-- TH232. Only the enrolled command recipient can receive the encrypted parts.
create table agent_threads.native_prompt_parts (
    account_id uuid not null,
    batch uuid not null,
    part integer not null check (part between 0 and 31),
    total integer not null check (total between 1 and 32 and part < total),
    sealed bytea not null check (octet_length(sealed) between 1 and 540000),
    fingerprint bytea not null check (octet_length(fingerprint) = 32),
    expires timestamptz not null default clock_timestamp() + interval '20 minutes',
    command_id text,
    primary key (account_id, batch, part),
    foreign key (account_id, command_id) references agent_threads.remote_commands(account_id, command_id) on delete cascade
);
create index native_prompt_expiry on agent_threads.native_prompt_parts(expires);
create index native_prompt_command on agent_threads.native_prompt_parts(account_id,command_id);

create function agent_threads.drop_prompt_parts() returns trigger language plpgsql as $$
begin
    delete from agent_threads.native_prompt_parts where account_id = old.account_id and command_id = old.command_id;
    return new;
end
$$;
create trigger drop_prompt_parts after update of payload on agent_threads.remote_commands
    for each row when (old.payload is not null and new.payload is null and old.payload ? 'files')
    execute function agent_threads.drop_prompt_parts();

-- Record the last authenticated Code poll separately from metrics and ping.
alter table metrics.daemons add column code_poll_at timestamptz,
    add column code_files boolean not null default false;
