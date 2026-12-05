-- A failed install or update of an application goes through the same outbox, dispatcher and
-- channels as a reminder (HOST-036, task H20). The kind `application_failed` joins the two
-- kind checks; its row has no check.
alter table notifications.outbox
    drop constraint outbox_kind_check,
    add constraint outbox_kind_check check (kind in (
        'down', 'up', 'still_down', 'certificate_expiry', 'domain_expiry', 'test', 'reminder',
        'application_failed'
    ));

alter table notifications.deliveries
    drop constraint deliveries_kind_check,
    add constraint deliveries_kind_check check (kind in (
        'down', 'up', 'still_down', 'certificate_expiry', 'domain_expiry', 'test', 'reminder',
        'application_failed'
    ));
