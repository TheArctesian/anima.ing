-- The cancel of an application_apply (K10 Section 6.4.6 and Section 7, version 0.13; HOST-070;
-- task H322). The stop `cancel` goes only to a holder that was offered the item with the mark
-- `applicationApplyCancelV1`. The hub keeps that mark for each attempt, and the time at which the
-- operator asked the cancel of that attempt. The cancel is never kept in `jobs.jobs.stop_reason`,
-- so the hub before this migration reads each row of `jobs.jobs` (ROL-034).
create table jobs.application_apply_cancel_offers (
    job_id   uuid        not null references jobs.jobs (id) on delete cascade,
    attempt  bigint      not null check (attempt > 0),
    asked_at timestamptz null,
    primary key (job_id, attempt)
);
