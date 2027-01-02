-- The accounts of a person at DNS providers and the exact changes of their records (K2 1240;
-- HOST-076, tasks H354 and H357).
--
-- `dns_accounts`: the token is sealed in `credentials.source_secrets` under the id of the account,
-- and `secret_id` names it. `fingerprint` is the SHA-256 of the token: one token is not connected
-- twice. `fault` is the last refusal of the token, and null while it works.
--
-- `dns_changes`: one row for each proposal. The first group of columns never changes. A row goes
-- with its account. `by_person` is false for a proposal of an API key or a declared agent.
--
-- `dns_made`: the records that Anima made, by the identifiers of the provider. It has no foreign
-- key, so that Anima knows its records again when the person connects the account a second time.
--
-- No row holds a token (LOG-007). The migration only adds.

create table hosting_domains.dns_accounts (
    id uuid primary key,
    provider text not null check (provider ~ '^[a-z]{2,32}$'),
    label text not null check (char_length(label) between 1 and 100),
    secret_id uuid not null,
    fingerprint bytea not null check (octet_length(fingerprint) = 32),
    fault text null,
    connected_at timestamptz not null,
    unique (provider, fingerprint)
);

create table hosting_domains.dns_changes (
    id uuid primary key,
    account_id uuid not null references hosting_domains.dns_accounts (id) on delete cascade,
    domain text not null,
    domain_name text not null,
    action text not null check (action in ('create', 'replace', 'remove')),
    record text null check ((record is null) = (action = 'create')),
    before jsonb null check ((before is null) = (action = 'create')),
    after jsonb null check ((after is null) = (action = 'remove')),
    seen text not null check (seen ~ '^[0-9a-f]{64}$'),
    digest text not null check (digest ~ '^[0-9a-f]{64}$'),
    proposed_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > proposed_at),
    by_person boolean not null,

    state text not null check (state in ('waiting', 'writing', 'done', 'failed', 'unknown')),
    fault text null,
    approved_at timestamptz null check ((approved_at is null) = (state = 'waiting'))
);

create index dns_changes_open on hosting_domains.dns_changes (account_id, domain)
    where state in ('writing', 'unknown');

create table hosting_domains.dns_made (
    provider text not null,
    domain text not null,
    record text not null,
    made_at timestamptz not null,
    primary key (provider, domain, record)
);
