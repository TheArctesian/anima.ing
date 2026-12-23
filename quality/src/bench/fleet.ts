// The sub-command `fleet`: make a fleet template database (migrated by the hub itself, then filled in SQL).
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { numberOf, valueOf } from "./arguments.ts";
import { FLEET_CLUSTER, hubEnvironment, hubFolder } from "./hub/session.ts";
import { clientEnvironment, psql, startServer, stopServer, type Server } from "./postgres.ts";
import { RUNS_DIR } from "./run-record.ts";
import { commitOf } from "./count/tree.ts";

export const OPERATOR = { username: "perf", password: "perf-harness-pass-1" };

export interface FleetShape {
  name: string;
  devices: number;
  checksPerDevice: number;
  skew: number;
  rawDays: number;
}

/** The three fleets of the charter, a small one to develop with and an empty one, a new hub with its operator only; `--raw-days` shortens the raw history only. */
export function fleetShape(kind: string, rawDays: number): FleetShape {
  if (kind === "double") return { name: "fleet_double", devices: 2000, checksPerDevice: 10, skew: 1, rawDays };
  if (kind === "small") return { name: "fleet_small", devices: 100, checksPerDevice: 10, skew: 1, rawDays: 1 };
  if (kind === "skew") return { name: "fleet_skew", devices: 1000, checksPerDevice: 10, skew: 100, rawDays };
  if (kind === "empty") return { name: "fleet_empty", devices: 0, checksPerDevice: 0, skew: 1, rawDays: 0 };
  return { name: "fleet_1000", devices: 1000, checksPerDevice: 10, skew: 1, rawDays };
}

function ensureRoles(server: Server, root: string): void {
  if (psql(server, "postgres", "SELECT 1 FROM pg_roles WHERE rolname = 'anima_owner';").trim() === "1") return;
  const folder = mkdtempSync(join(server.dir, "roles-"));
  writeFileSync(join(folder, "pw"), "unused-with-trust\n");
  const done = Bun.spawnSync(
    [join(server.tools, "psql"), "-X", "-q", "-v", "ON_ERROR_STOP=1", "-h", server.socketDir, "-p", String(server.port), "-d", "postgres",
      "-f", join(root, "deploy", "postgres", "roles.sql")],
    { env: { ...process.env, ANIMA_OWNER_PASSWORD_FILE: join(folder, "pw"), ANIMA_HUB_PASSWORD_FILE: join(folder, "pw") }, stderr: "inherit" },
  );
  rmSync(folder, { recursive: true, force: true });
  if (done.exitCode !== 0) throw new Error("bench: roles.sql failed");
}

interface HubCall {
  tree: string;
  folder: string;
  urlFile: string;
}

function hubCommand({ tree, folder, urlFile }: HubCall, args: string[], stdin?: string): void {
  const env = hubEnvironment(folder, join(folder, urlFile), { tree, fleet: "" }, 18999);
  const done = Bun.spawnSync([join(tree, "target", "release", "anima-hub"), ...args], {
    env, stdin: stdin === undefined ? "ignore" : Buffer.from(stdin), stdout: "inherit", stderr: "inherit",
  });
  if (done.exitCode !== 0) throw new Error(`bench: anima-hub ${args.join(" ")} failed with exit ${done.exitCode}`);
}

/** Rows and bytes of each table (a partitioned table sums its partitions). */
export function volumes(server: Server, database: string): { table: string; rows: number; bytes: number }[] {
  const partitioned = `SELECT t.parent, sum(t.rows)::bigint, sum(t.bytes)::bigint FROM (
      SELECT coalesce(pn.nspname || '.' || p.relname, n.nspname || '.' || c.relname) AS parent,
             greatest(c.reltuples, 0) AS rows, pg_total_relation_size(c.oid) AS bytes
      FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
      LEFT JOIN pg_inherits i ON i.inhrelid = c.oid LEFT JOIN pg_class p ON p.oid = i.inhparent
      LEFT JOIN pg_namespace pn ON pn.oid = p.relnamespace
      WHERE c.relkind = 'r' AND n.nspname NOT IN ('pg_catalog', 'information_schema', 'pg_toast')) t
    GROUP BY t.parent HAVING sum(t.bytes) > 16384 ORDER BY 3 DESC;`;
  return psql(server, database, partitioned).trim().split("\n").filter((line) => line !== "").map((line) => {
    const [table = "", rows = "0", bytes = "0"] = line.split("|");
    return { table, rows: Number(rows), bytes: Number(bytes) };
  });
}

export function fillWith(server: Server, shape: Pick<FleetShape, "name">, file: string, variables: string[]): void {
  const filled = Bun.spawnSync(
    [join(server.tools, "psql"), "-X", "-v", "ON_ERROR_STOP=1", ...variables.flatMap((pair) => ["-v", pair]),
      "-h", server.socketDir, "-p", String(server.port), "-U", "anima_owner", "-d", shape.name, "-f", join(import.meta.dir, file)],
    { stdout: "inherit", stderr: "inherit", env: clientEnvironment(server) },
  );
  if (filled.exitCode !== 0) throw new Error(`bench: ${file} failed`);
}

/** The variables of `fleet.sql` that every fleet gives. */
export function shapeVariables(shape: FleetShape): string[] {
  return [`devices=${shape.devices}`, `checks_per_device=${shape.checksPerDevice}`, `skew_device_factor=${shape.skew}`, `raw_days=${shape.rawDays}`];
}

/** The sub-command `fleet-advance`: move the "now" of a fleet template to the present (raw rows and minute buckets). */
export function fleetAdvance(_root: string, args: string[]): number {
  const shape = fleetShape(valueOf(args, "--kind") ?? "normal", 30);
  const server = startServer(FLEET_CLUSTER);
  try {
    const started = performance.now();
    fillWith(server, shape, "fleet-advance.sql", []);
    console.log(`bench: ${shape.name} advanced in ${Math.round((performance.now() - started) / 1000)} s`);
    return 0;
  } finally {
    stopServer(server);
  }
}

export function fleet(root: string, args: string[]): number {
  const tree = valueOf(args, "--tree") ?? root;
  const kind = fleetShape(valueOf(args, "--kind") ?? "normal", numberOf(args, "--raw-days", 30));
  const shape = {
    ...kind, denseDays: numberOf(args, "--dense-days", kind.rawDays), sampleDenseDays: numberOf(args, "--sample-dense-days", kind.rawDays),
  };
  const server = startServer(FLEET_CLUSTER);
  try {
    ensureRoles(server, root);
    psql(server, "postgres", `DROP DATABASE IF EXISTS ${shape.name} WITH (FORCE); CREATE DATABASE ${shape.name} OWNER anima_owner;
      REVOKE CONNECT, TEMPORARY ON DATABASE ${shape.name} FROM PUBLIC; GRANT CONNECT ON DATABASE ${shape.name} TO anima_runtime;`);
    const folder = hubFolder(server, shape.name);
    const started = performance.now();
    hubCommand({ tree, folder, urlFile: "owner.url" }, ["migrate"]);
    hubCommand({ tree, folder, urlFile: "hub.url" }, ["operator", "set", OPERATOR.username], `${OPERATOR.password}\n`);
    const migratedMs = performance.now() - started;
    rmSync(folder, { recursive: true, force: true });
    if (shape.devices > 0) fillWith(server, shape, "fleet.sql", [...shapeVariables(shape), `dense_days=${shape.denseDays}`, `sample_dense_days=${shape.sampleDenseDays}`]);
    const report = {
      fleet: shape, commit: commitOf(tree, "HEAD"), made: new Date().toISOString(),
      migrate_ms: Math.round(migratedMs), fill_ms: Math.round(performance.now() - started - migratedMs),
      database_bytes: Number(psql(server, "postgres", `SELECT pg_database_size('${shape.name}');`).trim()),
      tables: volumes(server, shape.name),
    };
    const out = join(RUNS_DIR, `fleet-volumes-${shape.name}.json`);
    writeFileSync(out, JSON.stringify(report, null, 2) + "\n");
    console.log(`bench: ${shape.name} made in ${Math.round((performance.now() - started) / 1000)} s; volumes in ${out}`);
    return 0;
  } finally {
    stopServer(server);
  }
}
