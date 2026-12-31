-- The accounts of agent programs on the hub (range 1100-1119; THR-341 to THR-350, task TH255 of
-- docs/proposals/agent-threads.md; approved under CON-001).
--
-- `agent_accounts` holds what a read may give. `program` has a form and no list: the hub checks it
-- against its catalogue, so a new program needs no migration. `device_id` names the computer of a
-- copy, with no foreign key as `bots.device_id`.
--
-- `agent_account_values` holds the value of an account, sealed with the credential key of the hub
-- under the context `bots.agent_account_values:<account>:<program>:<kind>`, so a value that is moved
-- to a different account, program or kind does not open. The backup leaves its rows out (THR-264):
-- after a restore an account keeps its label and its bots, and needs a new sign-in. `copy` is the
-- revision of K12 Section 8.1, from the sequence of the copies of before, so it never repeats.
--
-- `bots.hub_sign_ins` stays: a hub of before this release writes it (ROL-034). Each start of the hub
-- moves its rows here, because only the hub can open and seal a value.
create table bots.agent_accounts (
    id             uuid        primary key,
    program        text        not null check (program ~ '^[a-z][a-z0-9_-]{0,63}$'),
    label          text        not null check (char_length(label) between 1 and 40),
    kind           text        not null check (kind in ('hub_sign_in', 'computer_copy', 'api_key')),
    device_id      uuid,
    is_default     boolean     not null default false,
    state          text        not null default 'not_used'
                               check (state in ('not_used', 'working', 'needs_sign_in')),
    failure        text        check (failure in ('refused', 'computer_signed_out', 'value_missing')),
    last_worked_at timestamptz,
    last_failed_at timestamptz,
    tested_at      timestamptz,
    added_at       timestamptz not null,
    signed_in_at   timestamptz not null,
    constraint agent_accounts_label unique (program, label),
    constraint agent_accounts_device check ((kind = 'computer_copy') = (device_id is not null)),
    constraint agent_accounts_failure check ((state = 'needs_sign_in') = (failure is not null))
);

create unique index agent_accounts_one_default on bots.agent_accounts (program) where is_default;

create table bots.agent_account_values (
    account_id uuid   primary key references bots.agent_accounts (id) on delete cascade,
    copy       bigint not null default nextval('bots.hub_sign_in_copies') check (copy >= 1),
    key_id     text   not null check (char_length(key_id) between 1 and 255),
    nonce      bytea  not null check (octet_length(nonce) = 24),
    ciphertext bytea  not null check (octet_length(ciphertext) between 17 and 65552)
);

-- No foreign key: the account of a bot can be deleted, and the bot then keeps its identifier and is
-- Broken. It must not fall to the default account (THR-342).
alter table bots.bots add column account_id uuid;
