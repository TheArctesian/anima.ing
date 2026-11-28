-- Who set a stored credential (K1 `VncSettings.credentialSource`; LVS-005, R-NEW-lvs): an
-- operator who typed it, or the daemon of the device. Each row that exists was typed by an
-- operator. A new store replaces the row, so the column always tells the current value's source.
--
-- Privileges: migration 0001's default privileges already cover credentials.secrets.
alter table credentials.secrets
    add column entered_by text not null default 'operator',
    add constraint secrets_entered_by_check check (entered_by in ('operator', 'daemon'));
