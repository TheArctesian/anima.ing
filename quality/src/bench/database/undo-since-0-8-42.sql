-- Takes a database of this tree back to the tables of the release 0.8.42: what the migrations after it made goes, and so do their rows
-- in the ledger. When a newer release is the previous one, write the same for the migrations after that release.
BEGIN;
ALTER TABLE devices.devices DROP COLUMN quality_preset, DROP COLUMN mac_address_reported;
DROP TABLE devices.network_interfaces;
ALTER TABLE sessions.sessions DROP COLUMN quality_reports, DROP COLUMN mean_hub_round_trip_ms, DROP COLUMN mean_gateway_round_trip_ms,
    DROP COLUMN mean_processing_lag_ms, DROP COLUMN mean_frames_per_second, DROP COLUMN mean_dropped_frames_per_second,
    DROP COLUMN mean_bytes_per_second;
DROP TABLE jobs.test_builders;
DELETE FROM public.anima_compatible_migrations WHERE version IN (140, 150, 680, 997);
DELETE FROM public._sqlx_migrations WHERE version IN (140, 150, 680, 997);
COMMIT;
