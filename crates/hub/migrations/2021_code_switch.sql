-- Code becomes an extension (EXT-021). A hub that is in use keeps it on, so an update never takes
-- the page away; a new hub has no operator yet and starts with it off, as with each extension
-- (EXT-001). This is the one row of this table that `setExtension` does not write.
insert into extensions.switches (key, is_on, changed_at, changed_by)
select 'code', true, now(), 'migration'
where exists (select 1 from access.operators)
on conflict (key) do nothing;
