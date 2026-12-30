// D19: the write-ahead log of one stored batch of metrics, on the carried server with its own settings (full_page_writes is on). Each device
// of the small fleet stores one batch every 10 seconds of the data's time, and the run is one interval between two checkpoints.
import { numberOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { BenchError } from "../../hub/runs.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { asSuperuser, carriedContext, copyOfFleet, onPlace, serve, signedIn, terminate, type Place } from "../place.ts";

const SERIES = 14;
const SECONDS_BETWEEN_BATCHES = 10;
/** 300 seconds, the checkpoint_timeout of the server, at one batch every 10 seconds. */
const ROUNDS = 30;

function aggregate(table: string): string {
  return `to_${table} AS (INSERT INTO metrics.${table} AS a (series_id, bucket, avg, min, max, count)
    SELECT series_id, bucket, sum(value / n), min(value), max(high), count(*)::int4
    FROM (SELECT series_id, date_trunc('${table}', at, 'UTC') AS bucket, value, COALESCE(max, value) AS high,
                 count(*) OVER (PARTITION BY series_id, date_trunc('${table}', at, 'UTC')) AS n FROM kept) folded
    GROUP BY series_id, bucket
    ON CONFLICT (series_id, bucket) DO UPDATE SET
      avg = a.avg + (excluded.avg - a.avg) * (excluded.count::float8 / (a.count + excluded.count)),
      min = LEAST(a.min, excluded.min), max = GREATEST(a.max, excluded.max), count = a.count + excluded.count)`;
}

/** ADD_POINTS_SQL of crates/hub/src/fleet/metrics/store/points.rs. */
const ADD_POINTS = `WITH pushed AS (
    SELECT s.id AS series_id, w.at, w.value, w.max
    FROM unnest($2::text[], $3::text[], $4::timestamptz[], $5::float8[], $6::float8[]) AS w(kind, label, at, value, max)
    JOIN metrics.series s ON s.device_id = $1 AND s.kind = w.kind AND s.label = w.label),
  added AS (INSERT INTO metrics.samples (series_id, at, value) SELECT series_id, at, value FROM pushed
    ON CONFLICT (series_id, at) DO NOTHING RETURNING series_id, at),
  kept AS (SELECT pushed.* FROM pushed JOIN added USING (series_id, at)),
  ${["minute", "hour", "day"].map(aggregate).join(",\n  ")}
  SELECT count(*) FROM kept`;

interface LogState {
  /** The position in the write-ahead log, in bytes. */
  position: number;
  pageImages: number;
  checkpoints: number;
}

function logState(place: Place): LogState {
  const [position = 0, pageImages = 0, checkpoints = 0] = psql(asSuperuser(place), "postgres", `SELECT pg_wal_lsn_diff(pg_current_wal_insert_lsn(), '0/0'),
    (SELECT wal_fpi FROM pg_stat_wal), (SELECT num_timed + num_requested FROM pg_stat_checkpointer);`).trim().split("|").map(Number);
  return { position, pageImages, checkpoints };
}

/** One batch of each device for the moment `start` plus `round` steps, each in a transaction of its own; returns how many batches were stored. */
function storeRound(place: Place, start: string, round: number): number {
  const hub = signedIn(place, "hub");
  const kept = psql(hub, hub.database, `SET synchronous_commit = off;
    PREPARE add_points(uuid, text[], text[], timestamptz[], float8[], float8[]) AS ${ADD_POINTS};
    SELECT format('EXECUTE add_points(%L, %L, %L, %L, %L, %L)', device_id, array_agg(kind ORDER BY id), array_agg(label ORDER BY id),
        array_agg(at), array_agg(value ORDER BY id), array_agg(value + 1 ORDER BY id))
    FROM (SELECT s.*, '${start}'::timestamptz + ${round * SECONDS_BETWEEN_BATCHES} * interval '1 second' AS at, 40 + random() * 20 AS value,
                 row_number() OVER (PARTITION BY device_id ORDER BY id) AS place FROM metrics.series s) chosen
    WHERE place <= ${SERIES} GROUP BY device_id HAVING count(*) = ${SERIES} ORDER BY device_id
    \\gexec
  `).trim().split("\n");
  const wrong = kept.find((count) => count !== String(SERIES));
  if (wrong !== undefined) throw new BenchError(`a batch kept "${wrong}" points and not ${SERIES}`);
  return kept.length;
}

export const batchLog: Command = (root, args) => {
  const context = carriedContext(root, args);
  const rounds = numberOf(args, "--rounds", ROUNDS);
  return onPlace(copyOfFleet(context), async (place) => {
    const serving = await serve(place);
    const superuser = asSuperuser(place);
    // The log of autovacuum is not that of a batch.
    psql(superuser, "postgres", "ALTER SYSTEM SET autovacuum = off;");
    psql(superuser, "postgres", "SELECT pg_reload_conf();");
    const pages = psql(superuser, "postgres", "SHOW full_page_writes;").trim();
    if (pages !== "on") throw new BenchError(`full_page_writes is ${pages}`);
    const hub = signedIn(place, "hub");
    const start = psql(hub, hub.database, `SELECT metrics.ensure_day_partition(now()); SELECT metrics.ensure_day_partition(now() + interval '1 day');
      SELECT date_bin('10 seconds', now(), '2000-01-01Z');`).trim().split("\n").at(-1) ?? "";
    psql(superuser, "postgres", "CHECKPOINT;");
    const before = logState(place);
    const roundBytes: number[] = [];
    let [batches, position] = [0, before.position];
    for (let round = 0; round < rounds; round++) {
      batches += storeRound(place, start, round);
      const next = logState(place).position;
      roundBytes.push(next - position);
      position = next;
    }
    const after = logState(place);
    if (after.checkpoints !== before.checkpoints) throw new BenchError("a checkpoint fell into the run");
    await terminate(serving, false);
    const devices = batches / rounds;
    const mean = (values: number[]): number => values.reduce((total, value) => total + value, 0) / (values.length * devices);
    const counts = {
      batch: mean(roundBytes), "first-round": mean(roundBytes.slice(0, 1)), "first-1000": mean(roundBytes.slice(0, Math.ceil(1000 / devices))), "last-round": mean(roundBytes.slice(-1)),
    };
    const pageImages = (after.pageImages - before.pageImages) / batches;
    record({
      metric: "d19-batch-log", commit: context.commit, unit: "bytes", samples: roundBytes.map((bytes) => bytes / devices),
      clock: { start: "the insert position of the log after a CHECKPOINT", stop: "the position after the last batch", where: "pg_wal_lsn_diff of the carried server" },
      counts: { ...counts, batches, devices, series: SERIES, page_images: pageImages },
      notes: ["one value is the mean of a batch in one round of all devices", "only ADD_POINTS_SQL: the other writes of a push are not in it", "autovacuum is off"],
    });
    for (const [part, bytes] of Object.entries(counts)) console.log(`METRIC BatchLog.${part} ${(bytes / 1000).toFixed(3)} KB`);
    console.log(`METRIC BatchLog.page-images ${pageImages.toFixed(3)} count`);
    console.log(`METRIC BatchLog.batches ${batches} count`);
  });
};
