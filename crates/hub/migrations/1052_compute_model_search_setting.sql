-- The community search of Hugging Face (R-NEW-modelbrowse; compute plan Section 4.1.1): whether
-- `modelHubSearch` can look at each owner. Off by default. The migration adds one column with a
-- constant default to a table of one row, so it is cheap (DB-010); it copies no data.

alter table compute.library_settings
    add column community_search boolean not null default false;
