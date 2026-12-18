-- A local browser connection never has a provider credential on the hub.
alter table library.connection
    alter column secret_id drop not null,
    drop constraint connection_provider_check,
    add constraint connection_provider_check check (
        (secret_id is not null and provider in ('Hardcover','Goodreads','Letterboxd'))
        or (secret_id is null and provider in ('Audible','Goodreads','StoryGraph','Kindle','Letterboxd'))
    );
