-- A revocation deletes the credential. Keep only the fact that this device has
-- already had one, independent of audit retention and daemon re-enrolment.
CREATE TABLE compute.model_address_registrations (
    device_id uuid PRIMARY KEY REFERENCES devices.devices(id) ON DELETE CASCADE
);
REVOKE UPDATE, DELETE ON compute.model_address_registrations FROM anima_runtime;

-- If an audit partition is gone, devices that existed during the gap need
-- explicit registration. Never infer first use from incomplete history.
WITH gap AS (
    SELECT max(c.entry_at) AS last_missing
    FROM events.audit_chain c
    WHERE NOT EXISTS (
        SELECT 1 FROM events.audit_log a WHERE a.at = c.entry_at AND a.id = c.entry_id
    )
)
INSERT INTO compute.model_address_registrations (device_id)
SELECT device_id FROM compute.model_address_credentials
UNION
SELECT d.id FROM devices.devices d, gap
WHERE d.created_at <= gap.last_missing
   OR EXISTS (
       SELECT 1 FROM events.audit_log a
       WHERE a.target_id = d.id::text AND a.change ? 'model_address_credential'
   );
