-- When a machine last asked for work with its applications switch on.
--
-- One daemon sends some claims for applications and some for other work, so the last claim alone
-- does not tell whether the machine hosts applications. The migration only adds.

alter table jobs.machines add column applications_on_at timestamptz;
