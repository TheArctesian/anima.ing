-- The accounts of a person at cloud providers and the servers that Anima made in them (K2 1160;
-- CVM-030).
--
-- `accounts`: `provider` is the key of the crate `cloud-servers`. The credentials are sealed in
-- `credentials.source_secrets` under the id of the account, and `secret_id` names them.
-- `fingerprint` is the SHA-256 of the credentials: one account is not connected twice. `fault` is
-- the last refusal in plain words, and null while the account works.
--
-- `servers`: one row for each server that Anima ordered, written before the order, so that a hub
-- that stops in the middle finds it again by its name. `provider_id` is null until the provider
-- gave one. `follow` is what the adapter needs to follow the creation; it holds no secret.
-- `device_id` is the device that the server became. A row goes when the server is deleted or its
-- account is disconnected; to disconnect deletes nothing at the provider.
--
-- No row holds a credential, an invite, a claim or an install code (LOG-007). The migration only
-- adds.

create schema cloud_servers;

create table cloud_servers.accounts (
    id uuid primary key,
    provider text not null check (provider ~ '^[a-z]{2,32}$'),
    label text not null check (char_length(label) between 1 and 100),
    state text not null check (state in ('connected', 'failing')),
    secret_id uuid not null,
    fingerprint bytea not null check (octet_length(fingerprint) = 32),
    fault text null,
    connected_at timestamptz not null,
    unique (provider, fingerprint)
);

create table cloud_servers.servers (
    id uuid primary key,
    account_id uuid not null references cloud_servers.accounts (id) on delete cascade,
    provider_id text null,
    name text not null unique check (name ~ '^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$'),
    location text not null,
    server_type text not null,
    image text not null,
    state text not null check (state in ('creating', 'joining', 'joined', 'failed')),
    follow text not null default '',
    fault text null,
    device_id uuid null references devices.devices (id) on delete set null,
    created_at timestamptz not null
);

create index servers_account on cloud_servers.servers (account_id);
create index servers_device on cloud_servers.servers (device_id);
