-- The update check of a daemon (K2 range 0320-0349; R-908 item 1, ROL-031, ROL-050).
--
-- Adds the fixed identifier `update` (CHK-009: the earlier ids keep their meaning). The hub makes
-- one such check for each device whose daemon can update itself, reports it Down when the daemon
-- rolls back or a rollout stops at it and Up at its next passed update, and removes it when the
-- daemon no longer updates itself. No probe runs it, so it is never due. One device has at most
-- one update check. Privileges are unchanged: the table grants of 0001 cover the new index.
alter table checks.checks drop constraint checks_type_check;
alter table checks.checks
    add constraint checks_type_check check (type in (
        'icmp', 'tcp', 'tls', 'http', 'dns', 'push', 'group',
        'docker', 'systemd', 'snmp', 'tailscale_ping',
        'domain_expiry', 'update'
    ));

create unique index checks_one_update on checks.checks (device_id) where type = 'update';
