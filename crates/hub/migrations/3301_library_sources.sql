-- LIB-007, LIB-010. URLs with feed keys and device grants live only in credentials.
create table library.connection (
    id uuid primary key,
    provider text not null check (provider in ('Hardcover','Goodreads','Letterboxd')),
    label text not null check (length(trim(label)) between 1 and 100),
    secret_id uuid not null unique,
    state text not null check (state in ('waiting','queued','syncing','ready','retry','expired')),
    next_run timestamptz not null default now(),
    checked timestamptz,
    lease uuid,
    unique(provider,label)
);
create table library.incoming (
    account_id uuid not null references library.connection on delete cascade,
    external_id text not null,
    payload jsonb not null,
    primary key(account_id, external_id)
);
create table library.film (
    id uuid primary key,
    title text not null check(length(trim(title)) between 1 and 500),
    released library.year,
    format text not null check(format in ('digital','dvd','bluray')),
    place_id uuid,
    revision int not null default 1,
    check(format <> 'digital' or place_id is null)
);
create index film_place on library.film(place_id);
create table library.viewing (
    id uuid primary key,
    film_id uuid not null references library.film,
    watched date not null,
    account_id uuid,
    external_id text,
    unique(account_id,external_id)
);
create index film_viewings on library.viewing(film_id,watched);
-- A retained image lives in Files under library_scan:<batch_id>. The photo itself
-- is never copied into a proposal or the events log.
alter table library.capture add column captured timestamptz not null default now();
create index capture_copy on library.capture(copy_id);
create index annotation_copy on library.annotation(copy_id);
