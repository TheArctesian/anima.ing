-- The key of a device (K2 0710-0729; R-NEW-w7key; K10 Section 15, K8 Section 12).
--
-- `hub_identity` holds the one row of the identity of the hub, which each signature of a daemon
-- names, and the time the hub first started with this migration, from which a device that
-- enrolled before it has 7 days to give its first key with no person (K10 Section 15.4). A hub
-- restored from its database keeps both.
--
-- `daemons.before_keys` marks each daemon enrolled before this migration: the rows that exist
-- now take true, each later row false. `daemons.rotate_asked_at` is the time the operator asked
-- for a rotation at once; a renewal with a new key clears it.
--
-- `device_keys` holds each public key a device gave, with its state. A key that was `confirmed`
-- or `retired` for a device is never taken again for it by `POST /daemon/v1/device-key`; only a
-- new enrolment, whose code the operator made, confirms it again. `next` is the key a renewal brought,
-- kept beside the next token: the first use of that token makes it `confirmed`.
--
-- `signature_nonces` holds each pair of device and nonce for 300 seconds (K10 Section 15.6).
--
-- New tables and nullable or defaulted columns only: no table rewrite (DB-010).

create table metrics.hub_identity (
    singleton boolean primary key default true check (singleton),
    hub_id uuid not null,
    keys_since timestamptz not null
);

insert into metrics.hub_identity (hub_id, keys_since) values (gen_random_uuid(), now());

alter table metrics.daemons add column before_keys boolean not null default true;
alter table metrics.daemons alter column before_keys set default false;
alter table metrics.daemons add column rotate_asked_at timestamptz null;

create table metrics.device_keys (
    device_id uuid not null
        references devices.devices (id) on delete cascade,
    key_id text not null check (key_id ~ '^[A-Za-z0-9_-]{43}$'),
    public_der bytea not null check (length(public_der) = 91),
    kind text not null check (kind in ('hardware', 'file')),
    state text not null check (state in ('waiting', 'confirmed', 'retired', 'next')),
    first_use boolean not null default false,
    added_at timestamptz not null,
    address inet null,
    confirmed_at timestamptz null,
    retired_at timestamptz null,
    last_signed_at timestamptz null,
    primary key (device_id, key_id)
);

create unique index device_keys_one_confirmed on metrics.device_keys (device_id)
    where state = 'confirmed';
create unique index device_keys_one_waiting on metrics.device_keys (device_id)
    where state = 'waiting';
create unique index device_keys_one_next on metrics.device_keys (device_id)
    where state = 'next';

create table metrics.signature_nonces (
    device_id uuid not null
        references devices.devices (id) on delete cascade,
    nonce text not null check (nonce ~ '^[A-Za-z0-9_-]{22}$'),
    expires_at timestamptz not null,
    primary key (device_id, nonce)
);

create index signature_nonces_expiry on metrics.signature_nonces (expires_at);
