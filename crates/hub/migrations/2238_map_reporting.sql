-- D18-ATLAS-RESOLVE. A watermark outlives the coordinates, never the enrollment.
CREATE TABLE devices.map_reporting (
    device_id uuid PRIMARY KEY REFERENCES metrics.daemons(device_id) ON DELETE CASCADE,
    capable boolean NOT NULL DEFAULT false,
    seen_at timestamptz,
    capable_since timestamptz,
    share_location boolean NOT NULL DEFAULT false,
    reject_through timestamptz,
    withdrawn boolean NOT NULL DEFAULT false
);

INSERT INTO devices.map_reporting (device_id, capable, seen_at, reject_through, withdrawn)
SELECT device_id, true, observed_at, observed_at, latitude IS NULL
FROM devices.map_fixes;

-- Earlier releases allowed measured fixes even after opting out of estimates.
DELETE FROM devices.map_fixes USING devices.map_opt_out
WHERE map_fixes.device_id = map_opt_out.device_id;

-- K8 before migration 2226 accepted only system measurements.
UPDATE devices.map_fixes SET source='system' WHERE latitude IS NOT NULL AND source IS NULL;
