// D17 and D18: the disk that a database takes: a new one of the carried server with nothing in it, and the history of a bench fleet.
import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import type { Command } from "../../command.ts";
import { benchContext } from "../../hub/runs.ts";
import { FLEET_CLUSTER } from "../../hub/session.ts";
import { psql, startServer, stopServer, type Server } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { migrate } from "../migrate-fresh.ts";
import { asSuperuser, carriedContext, emptyPlace, onPlace, serve, signedIn, terminate } from "../place.ts";

const NO_CLOCK = { start: "none (a size)", stop: "none (a size)" };

const megabytes = (bytes: number): string => (bytes / 1e6).toFixed(3);

function bytesUnder(folder: string): number {
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .reduce((total, entry) => total + statSync(join(entry.parentPath, entry.name)).size, 0);
}

/** D17: the files of the cluster after its first start, `anima-hub migrate` and a clean stop; the write-ahead log is counted apart. */
export const newClusterSize: Command = (root, args) => {
  const context = carriedContext(root, args);
  return onPlace(emptyPlace(context), async (place) => {
    const serving = await serve(place);
    const { migrations } = migrate(context.tree, place);
    const [database = 0, maintenance = 0] = psql(asSuperuser(place), signedIn(place, "owner").database, `SELECT pg_database_size(current_database()),
      (SELECT sum(pg_database_size(oid)) FROM pg_database WHERE datname <> current_database());`).trim().split("|").map(Number);
    await terminate(serving, false);
    const cluster = join(place.root, "cluster");
    const log = bytesUnder(join(cluster, "pg_wal"));
    const counts = { cluster: bytesUnder(cluster) - log, "write-ahead-log": log, "hub-database": database, "other-databases": maintenance };
    record({
      metric: "d17-size-new-cluster", commit: context.commit, unit: "bytes", samples: [counts.cluster], counts: { ...counts, migrations },
      clock: { ...NO_CLOCK, where: "the lengths of the files under <root>/cluster after a clean stop" },
      notes: ["the PostgreSQL of this computer made the cluster in place of the carried tree"],
    });
    for (const [part, bytes] of Object.entries(counts)) console.log(`METRIC NewCluster.${part} ${megabytes(bytes)} MB`);
    console.log(`METRIC NewCluster.migrations ${migrations} count`);
  });
};

interface Relation {
  name: string;
  bytes: number;
}

/** The bytes of each table or index above 1 MB, the largest first; a partitioned one sums its partitions. */
function largest(server: Server, database: string, kind: "r" | "i"): Relation[] {
  const size = kind === "r" ? "pg_table_size(c.oid)" : "pg_relation_size(c.oid)";
  return psql(server, database, `SELECT name, sum(bytes) FROM (
      SELECT n.nspname || '.' || coalesce(p.relname, c.relname) AS name, ${size} AS bytes
      FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
      LEFT JOIN pg_inherits i ON i.inhrelid = c.oid LEFT JOIN pg_class p ON p.oid = i.inhparent
      WHERE c.relkind = '${kind}' AND n.nspname NOT IN ('pg_catalog', 'information_schema', 'pg_toast')) t
    GROUP BY name HAVING sum(bytes) > 1000000 ORDER BY 2 DESC, 1;`).trim().split("\n").filter((line) => line !== "").map((line) => {
    const [name = "", bytes = "0"] = line.split("|");
    return { name, bytes: Number(bytes) };
  });
}

/** D18: the bytes of a fleet's template database, which this only reads. */
export const fleetSize: Command = (root, args) => {
  const context = benchContext(root, args, 0);
  const server = startServer(FLEET_CLUSTER);
  try {
    const total = Number(psql(server, "postgres", `SELECT pg_database_size('${context.fleet}');`).trim());
    const [tables, indexes] = [largest(server, context.fleet, "r"), largest(server, context.fleet, "i")];
    const sum = (relations: Relation[]): number => relations.reduce((bytes, relation) => bytes + relation.bytes, 0);
    if (tables.length === 0 || sum(tables) + sum(indexes) > total) throw new Error("bench: the parts do not fit in the whole");
    record({
      metric: "d18-size-fleet", commit: context.commit, unit: "bytes", samples: [total],
      clock: { ...NO_CLOCK, where: "pg_database_size, pg_table_size and pg_relation_size" },
      counts: { fleet: context.fleet, tables: JSON.stringify(tables), indexes: JSON.stringify(indexes) },
      notes: ["events, notifications and sessions are empty in a fleet, so their tables are not in the list"],
    });
    console.log(`METRIC FleetDisk ${megabytes(total)} MB`);
    console.log(`METRIC FleetDisk.tables ${megabytes(sum(tables))} MB`);
    console.log(`METRIC FleetDisk.indexes ${megabytes(sum(indexes))} MB`);
    for (const { name, bytes } of tables) console.log(`METRIC FleetDisk.table.${name} ${megabytes(bytes)} MB`);
    for (const { name, bytes } of indexes) console.log(`METRIC FleetDisk.index.${name} ${megabytes(bytes)} MB`);
    return 0;
  } finally {
    stopServer(server);
  }
};
