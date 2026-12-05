-- The community search of Hugging Face is on by default (R-NEW-modelopen; compute plan Section 4.1.1).
-- A person can still turn it off. The table has one row, so the update is cheap (DB-010).

alter table compute.library_settings
    alter column community_search set default true;

update compute.library_settings set community_search = true;
