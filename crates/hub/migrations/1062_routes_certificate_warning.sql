-- The warning before the certificate of a route ends (range 1060-1079; CHK-007, NOT-006, task H22;
-- Section 12.5 of docs/proposals/hosted-applications-stage-2.md).
--
-- `warned_days`: the smallest threshold of the installation (notifications.settings,
-- `certificate_days`) already announced for this certificate, so each threshold sends one warning.
-- A new certificate clears it.
alter table routes.certificate
    add column warned_days smallint check (warned_days > 0);
