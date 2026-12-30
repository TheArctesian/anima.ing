-- A bot that the hub paused and the missed times of a day go through the same outbox, dispatcher and
-- channels as a reminder (THR-297, THR-298, THR-338; task TH235). Their rows have no check.
alter table notifications.outbox
    drop constraint outbox_kind_check,
    add constraint outbox_kind_check check (kind in (
        'down', 'up', 'still_down', 'certificate_expiry', 'domain_expiry', 'test', 'reminder',
        'application_failed', 'bot_paused', 'bot_missed'
    ));

alter table notifications.deliveries
    drop constraint deliveries_kind_check,
    add constraint deliveries_kind_check check (kind in (
        'down', 'up', 'still_down', 'certificate_expiry', 'domain_expiry', 'test', 'reminder',
        'application_failed', 'bot_paused', 'bot_missed'
    ));
