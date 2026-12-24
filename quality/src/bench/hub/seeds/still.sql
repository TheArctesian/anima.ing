-- After `readings`: every daemon counts as heard from for the next hour, so that no wave of a thousand "sent no metrics" events, half a minute
-- after the start, reaches a page that is watched at rest.
UPDATE metrics.daemons SET last_batch_at = now() + interval '1 hour', stale_at = NULL;
