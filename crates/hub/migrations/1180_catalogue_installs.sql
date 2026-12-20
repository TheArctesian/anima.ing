-- The catalogue entry of each installed application (K2 1180; R-918; HOST-065, HOST-066,
-- HOST-068; tasks H317 and H320). The first table of the domain `work/catalogue`, in the range
-- 1180-1199, the next free range after `work/containers`.
--
-- `installs`: one row for each managed application that the hub installed from the catalogue,
-- written in the transaction that queues the install. It holds the entry, its version and its
-- revision at the install, and the recipe that the install took: the text of the Compose file
-- (`compose.yaml`, or the GPU form of `backend`) and of `environment.example`. Neither holds a
-- value of the environment file of the machine: the example has no value for a generated
-- variable (Section 13.6 of hosted-applications-stage-2.md), and the generated values are never
-- written here. The hub compares the row with the catalogue that it ships to offer an update
-- and to show the change of the recipe; nothing changes the application by itself (ETH-004).
--
-- The row goes with the binding of the application (`jobs.application_machines`, a lower
-- range): a removal that ends well removes it. Privileges: migration 0001's default privileges
-- give `anima_runtime` what it needs on the new schema (K2 "Roles"). The migration only adds.

create schema catalogue;

create table catalogue.installs (
    application_id uuid primary key
        references jobs.application_machines (application_id) on delete cascade,
    device_id uuid not null references devices.devices (id) on delete cascade,
    entry_id text not null check (entry_id ~ '^[a-z0-9][a-z0-9_-]{0,62}$'),
    name text not null check (char_length(name) between 1 and 200),
    version text not null check (char_length(version) between 1 and 128),
    revision integer not null check (revision >= 1),
    recipe_revision text not null check (recipe_revision ~ '^[0-9a-f]{64}$'),
    backend text null check (backend in ('cuda', 'rocm')),
    compose text not null check (octet_length(compose) between 1 and 262144),
    environment_example text not null check (octet_length(environment_example) <= 65536),
    installed_at timestamptz not null
);

create index installs_device on catalogue.installs (device_id);
