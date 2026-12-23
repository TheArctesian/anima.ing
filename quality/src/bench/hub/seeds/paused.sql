-- No check runs, so that a hub at rest sends no probe and its scheduler finds nothing due.
UPDATE checks.checks SET paused = true;
VACUUM (ANALYZE) checks.checks;
