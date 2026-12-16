-- H128. Retain every existing stamp and leave earlier rollback jobs unstamped.
alter table jobs.application_history_work
    drop constraint application_history_work_kind_check,
    add constraint application_history_work_kind_check
        check (kind in ('install', 'update', 'remove', 'back'));
