-- H173 disposable candidate for the hostname draft of H118 and H119. This is not a migration and
-- no Hub code reads it. Each schema stands for one store that an operator can restore by itself:
-- the receipts, the recovery store with the hostname holds, and the witness, which stands for
-- rollback-resistant evidence outside both. A test restores one or both stores, never the witness.
-- Delete this file with the model tests when the tests of a real hostname hold land.
create schema h173_receipts;
create schema h173_recovery;
create schema h173_witness;

-- One hold for each canonical hostname across keys, connections and overlapping zones.
create table h173_recovery.holds (
    canonical_name text primary key,
    attempt_id uuid not null unique,
    requester_id uuid not null,
    connection_id uuid not null,
    sequence bigint not null
);

create table h173_receipts.receipts (
    id uuid primary key,
    attempt_id uuid not null unique,
    canonical_name text not null,
    requester_id uuid not null,
    connection_id uuid not null,
    sequence bigint not null
);

-- The witness records the intent before either store and seals it after both.
create table h173_witness.entries (
    sequence bigint primary key check (sequence > 0),
    attempt_id uuid not null unique,
    canonical_name text not null,
    requester_id uuid not null,
    connection_id uuid not null,
    receipt_id uuid not null unique,
    snapshot text not null,
    sealed boolean not null default false,
    retired_by uuid
);

-- A recovery revision binds the exact uncertain attempts. An independent operator confirms it.
create table h173_witness.recoveries (
    revision bigint generated always as identity primary key,
    uncertain uuid[] not null,
    prepared_by uuid not null,
    confirmed_by uuid,
    check (confirmed_by is distinct from prepared_by)
);
