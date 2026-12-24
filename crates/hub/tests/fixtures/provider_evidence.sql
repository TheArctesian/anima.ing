-- H184 disposable candidate for the review of provider evidence before a Cloudflare enrollment
-- (H115). This is not a migration and no Hub code reads it. It holds no real credential: a
-- revision stands for one sealed provider credential of a connection (the H115 contract), and its
-- `secret` is a synthetic string in place of the sealed bytes. The challenges and receipts bind
-- real Hub connections and requester keys. Delete this file with the model tests when the tests
-- of a real provider enrollment land.
create schema h184;

-- One row for each provider credential of a connection. Only the highest revision is current.
create table h184.credentials (
    connection_id uuid not null references hosting_domains.requests(id) on delete cascade,
    revision integer not null check (revision > 0),
    mode text not null check (mode in ('zone', 'tunnel')),
    secret text not null check (secret like 'synthetic-%'),
    created_at timestamptz not null,
    primary key (connection_id, revision)
);

-- A one-use challenge for one credential revision. The verifier signs it into its attestation.
-- A revoked requester key clears `requester_id`, as it does for the H115 and H116 requests.
create table h184.challenges (
    id uuid primary key,
    connection_id uuid not null,
    revision integer not null,
    requester_id uuid references access.api_tokens(id) on delete set null,
    issued_at timestamptz not null,
    expires_at timestamptz not null check (expires_at > issued_at),
    foreign key (connection_id, revision) references h184.credentials (connection_id, revision)
);

-- At most one accepted attestation for each challenge. The digest is the SHA-256 of the signed body.
create table h184.receipts (
    id uuid primary key,
    challenge_id uuid not null unique references h184.challenges(id),
    connection_id uuid not null,
    revision integer not null,
    digest text not null check (digest ~ '^[0-9a-f]{64}$'),
    verifier text not null,
    observed_at timestamptz not null,
    accepted_at timestamptz not null
);
