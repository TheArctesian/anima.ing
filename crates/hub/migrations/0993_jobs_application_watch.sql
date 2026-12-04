-- HOST-008 (R-212): the services of a queued apply and the TCP ports that it publishes past the
-- machine, read from its Compose file at the queue. A successful apply adds a check for each
-- service and a web interface entry for each port from this row; the row goes with its job.
create table jobs.application_watch (
    job_id uuid primary key references jobs.jobs (id) on delete cascade,
    services text[] not null,
    ports jsonb not null check (jsonb_typeof(ports) = 'array')
);
