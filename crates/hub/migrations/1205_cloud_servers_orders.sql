-- Several servers in one order (K2 1200; CVM-034).
--
-- `orders`: `id` comes from the plan that a person confirmed, so the same order arrives twice and is
-- written once. `asked` is what was confirmed: the kind, the names and the end. The price of a
-- month of all servers is in `monthly`, null when the provider did not say it. `asked` holds the IDs of SSH
-- keys and no secret (LOG-007).
--
-- `order_lines`: one row for each name. `server_id` is the row of `servers` that was written for it,
-- and stays when that server is deleted, so that a line is never ordered again. It is null for a
-- line that the provider or the hub refused, and `fault` says why. `sent_at` is set before the order
-- goes to the provider: a line that has it is never sent again. The migration only adds.

create table cloud_servers.orders (
    id uuid primary key,
    account_id uuid not null references cloud_servers.accounts (id) on delete cascade,
    asked jsonb not null,
    monthly double precision null check (monthly >= 0),
    created_at timestamptz not null
);

create index orders_account on cloud_servers.orders (account_id);

create table cloud_servers.order_lines (
    order_id uuid not null references cloud_servers.orders (id) on delete cascade,
    place integer not null check (place between 0 and 9),
    name text not null,
    server_id uuid null unique,
    fault text null,
    sent_at timestamptz null,
    primary key (order_id, place),
    unique (order_id, name),
    check (server_id is null or fault is null),
    check (server_id is not null or sent_at is null)
);
