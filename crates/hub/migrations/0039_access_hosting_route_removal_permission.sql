-- A later successful migration already installed a superset of this permission check.
do $migration$
begin
    if not exists (
        select 1 from _sqlx_migrations
        where version in (41, 42) and success
    ) then
        alter table access.api_tokens
            drop constraint api_tokens_permissions_check,
            add constraint api_tokens_permissions_check
                check (permissions <@ array['DEVICE_POLICY', 'DEVICE_LEASE', 'HOSTING_REQUEST',
                                            'HOSTING_DOMAIN_REQUEST', 'HOSTING_ROUTE_REQUEST',
                                            'HOSTING_ROUTE_REMOVAL_REQUEST']::text[]);
    end if;
end;
$migration$;
