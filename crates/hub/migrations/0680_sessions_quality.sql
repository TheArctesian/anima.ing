-- The summary of a remote display session (CMD-043, RA-067, R-911): written once, in the
-- transaction of its end. Null when the hub heard no number: an SSH session, a session from a
-- client older than R-911, or one that ended before its first report. The numbers hold no session
-- content (RA-008).
alter table sessions.sessions
    add column quality_reports integer null check (quality_reports >= 0),
    add column mean_hub_round_trip_ms double precision null check (mean_hub_round_trip_ms >= 0),
    add column mean_gateway_round_trip_ms double precision null
        check (mean_gateway_round_trip_ms >= 0),
    add column mean_processing_lag_ms double precision null check (mean_processing_lag_ms >= 0),
    add column mean_frames_per_second double precision null check (mean_frames_per_second >= 0),
    add column mean_dropped_frames_per_second double precision null
        check (mean_dropped_frames_per_second >= 0),
    add column mean_bytes_per_second double precision null check (mean_bytes_per_second >= 0);
