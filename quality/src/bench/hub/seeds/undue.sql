-- No check is due for an hour: like `paused` no result comes, but each device keeps its status and shows its readings.
UPDATE checks.checks SET next_due_at = now() + interval '1 hour';
VACUUM (ANALYZE) checks.checks;
