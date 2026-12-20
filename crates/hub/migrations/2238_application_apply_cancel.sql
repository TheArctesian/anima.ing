-- The cancel of an application_apply (K10 Section 6.4.6 and Section 7, version 0.13; HOST-070;
-- task H322). The stop `cancel` goes only to a holder that was offered the item with the mark
-- `applicationApplyCancelV1`; the mark of each attempt is kept, so that the hub knows whether the
-- holder can cancel.
alter table jobs.jobs drop constraint jobs_stop_reason_check;
alter table jobs.jobs add constraint jobs_stop_reason_check check (stop_reason in (
    'operator', 'runners_off', 'update', 'superseded', 'expired', 'cancel'
));

create table jobs.application_apply_cancel_offers (
    job_id  uuid    not null references jobs.jobs (id) on delete cascade,
    attempt bigint  not null check (attempt > 0),
    primary key (job_id, attempt)
);
