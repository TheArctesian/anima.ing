// Sample rows that a run writes through the carried server, so that its write-ahead log and its next checkpoint have work.
import { psql } from "../postgres.ts";
import { BenchError } from "../hub/runs.ts";
import { signedIn, type Place } from "./place.ts";

/** About `rows` samples of today, over all series, in transactions of one moment each; returns how many were written. */
export function writeSamples(place: Place, rows: number): number {
  const hub = signedIn(place, "hub");
  const count = (): number => Number(psql(hub, hub.database, "SELECT count(*) FROM metrics.samples WHERE at >= date_trunc('day', now(), 'UTC');").trim());
  const before = count();
  psql(hub, hub.database, `SELECT metrics.ensure_day_partition(now());
    SELECT format('INSERT INTO metrics.samples (series_id, at, value) SELECT id, date_trunc(''day'', now(), ''UTC'') + %s * interval ''10 seconds'' + interval ''1 ms'', %s FROM metrics.series', k, k)
    FROM generate_series(1, (SELECT greatest(1, ${rows} / count(*)) FROM metrics.series)) k
    \\gexec
  `);
  const written = count() - before;
  if (written < rows / 2) throw new BenchError(`only ${written} of ${rows} samples were written`);
  return written;
}
