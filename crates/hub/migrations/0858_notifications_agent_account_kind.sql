-- An account of an agent program that needs a new sign-in goes through the same outbox, dispatcher
-- and channels as a bot that the hub paused (THR-346; task TH256). Its rows have no check.
alter table notifications.outbox
    drop constraint outbox_kind_check,
    add constraint outbox_kind_check check (kind in (
        'down', 'up', 'still_down', 'certificate_expiry', 'domain_expiry', 'test', 'reminder',
        'application_failed', 'bot_paused', 'bot_missed', 'agent_account'
    ));

alter table notifications.deliveries
    drop constraint deliveries_kind_check,
    add constraint deliveries_kind_check check (kind in (
        'down', 'up', 'still_down', 'certificate_expiry', 'domain_expiry', 'test', 'reminder',
        'application_failed', 'bot_paused', 'bot_missed', 'agent_account'
    ));
