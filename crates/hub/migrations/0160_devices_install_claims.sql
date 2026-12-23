-- The install code that a computer joined with (HM-T33, CVM-033).
--
-- One row for each device that enrolled with an install claim: the SHA-256 of the newest one, never
-- the claim. It tells which server of an own cloud account the device is. The migration only adds.

create table devices.install_claims (
    device_id uuid primary key references devices.devices (id) on delete cascade,
    claim_sha256 bytea not null check (octet_length(claim_sha256) = 32)
);
