-- No credential bytes or reusable download tickets. Never remove the source
-- binding while a launch can be replayed.
alter table agent_threads.start_offers add column native_profile smallint not null default 0 check(native_profile between 0 and 2);
create table agent_threads.native_provider_leases (
  account_id uuid not null, device_id uuid not null, launch_id uuid not null,
  source uuid not null, source_enrollment uuid not null, target_enrollment uuid not null,
  program text not null check (program in ('codex','claude_code')),
  expires_at timestamptz not null, issued boolean not null default false, revoked boolean not null default false,
  primary key(account_id,launch_id),
  foreign key(account_id,device_id,launch_id) references agent_threads.launches(account_id,device_id,launch_id) on delete cascade,
  check(device_id<>source)
);
create index native_profile_sources on agent_threads.native_provider_leases(source,program) where not revoked;
create view agent_threads.live_native_profiles as
select g.* from agent_threads.native_provider_leases g
join metrics.daemons d on d.device_id=g.device_id and d.threshold_enrollment_generation=g.target_enrollment
join metrics.daemons f on f.device_id=g.source and f.threshold_enrollment_generation=g.source_enrollment
join bots.sign_in_sources s on s.device_id=g.source and s.program=g.program
where not g.revoked and s.state='signed_in' and s.copy='permitted'
and least(d.expires_at,f.expires_at,g.expires_at)>statement_timestamp();
