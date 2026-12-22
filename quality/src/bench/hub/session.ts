// A release hub on a fresh copy of a fleet template: started, signed in with a synthetic token, stopped.
import { randomBytes, createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { cloneCluster, databaseUrl, psql, removeClone, startServer, stopServer, type Server } from "../postgres.ts";
import { FAST_CPUS } from "../processes.ts";
import { plant } from "./seeds/seed.ts";

export const FLEET_CLUSTER = "fleet";
/** Fleet hosts are in TEST-NET 1 to 3 (RFC 5737) and every probe is refused, so the hub reaches nothing. */
export const DEFAULT_PROBE_DENY = "0.0.0.0/0,::/0";

export interface HubOptions {
  /** The measuring worktree: its `target/release/anima-hub` runs. */
  tree: string;
  /** The template database, for example `fleet_1000`. */
  fleet: string;
  port?: number;
  probeDeny?: string;
  /** Extra environment of the hub, for example `ANIMA_WEB_ROOT`. */
  env?: Record<string, string>;
  /** CPUs for `taskset`; empty to run unpinned, which is the default where `taskset` does not exist (macOS). */
  cpus?: string;
  /** Run on a copy-on-write clone of the whole fleet cluster, not on a FILE_COPY of the template. */
  clone?: boolean;
  /** Seeds that fill the run database before the start (see `seeds/seed.ts`). */
  seeds?: string[];
  /** Give the hub a folder of data keys, which seal positions, and one of files, which are sealed with them. */
  dataKeys?: boolean;
  log?: string;
}

export interface HubSession {
  origin: string;
  token: string;
  database: string;
  server: Server;
  process: Bun.Subprocess;
  /** `performance.now()` just before the hub process was spawned. */
  spawnedAt: number;
  folder: string;
  hubLog: string;
  clone: boolean;
  spawn: () => Bun.Subprocess;
}

let runNumber = 0;

/** Make the run database from the template, with the connect grant that TEMPLATE does not copy. */
export function runDatabase(server: Server, template: string): string {
  runNumber++;
  const name = `run_${process.pid}_${runNumber}`;
  psql(server, "postgres", `DROP DATABASE IF EXISTS ${name} WITH (FORCE);
    CREATE DATABASE ${name} TEMPLATE ${template} OWNER anima_owner STRATEGY FILE_COPY;
    REVOKE CONNECT, TEMPORARY ON DATABASE ${name} FROM PUBLIC;
    GRANT CONNECT ON DATABASE ${name} TO anima_runtime;`);
  psql(server, name, "CREATE EXTENSION IF NOT EXISTS pg_stat_statements;");
  return name;
}

/** The database that a run uses: a file copy in the fleet cluster, or the template itself, renamed, in a clone of that cluster. */
export function openFleet(fleet: string, clone: boolean): { server: Server; database: string } {
  if (!clone) {
    const server = startServer(FLEET_CLUSTER);
    return { server, database: runDatabase(server, fleet) };
  }
  const server = startServer(cloneCluster(FLEET_CLUSTER));
  const database = `run_${process.pid}_clone`;
  psql(server, "postgres", `ALTER DATABASE ${fleet} RENAME TO ${database};`);
  psql(server, database, "CREATE EXTENSION IF NOT EXISTS pg_stat_statements;");
  return { server, database };
}

/** A login token of the one operator, written as the hub writes it: SHA-256 of 32 random bytes (tokens.rs). */
export function insertToken(server: Server, database: string): string {
  const raw = randomBytes(32);
  const hash = createHash("sha256").update(raw).digest("hex");
  psql(server, database, `INSERT INTO access.api_tokens (id, operator_id, token_hash, kind, scope, expires_at, created_at)
    SELECT gen_random_uuid(), id, decode('${hash}', 'hex'), 'login', 'write', now() + interval '1 day', now() FROM access.operators;`);
  return raw.toString("base64url");
}

export function hubEnvironment(folder: string, urlFile: string, options: HubOptions, port: number): Record<string, string> {
  return {
    PATH: process.env["PATH"] ?? "/usr/bin",
    HOME: folder,
    ANIMA_LISTEN: `127.0.0.1:${port}`,
    ANIMA_KEY_FILE: join(folder, "key"),
    ANIMA_DATABASE_URL_FILE: urlFile,
    ANIMA_PERMITTED_NETWORKS: "127.0.0.0/8",
    ANIMA_PROBE_DENY: options.probeDeny ?? DEFAULT_PROBE_DENY,
    ANIMA_LOG: options.log ?? "warn",
    ...(options.dataKeys === true ? { ANIMA_DATA_KEY_DIR: join(folder, "data-keys"), ANIMA_FILES_DIR: join(folder, "files") } : {}),
    ...options.env,
  };
}

/** The folder of one hub: its key and its two URL files (owner migrates, hub serves). */
export function hubFolder(server: Server, database: string): string {
  const folder = mkdtempSync(join(process.env["XDG_RUNTIME_DIR"] ?? "/tmp", "anima-bench-"));
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "key"), randomBytes(32).toString("base64") + "\n", { mode: 0o600 });
  writeFileSync(join(folder, "hub.url"), databaseUrl({ ...server, user: "anima_hub" }, database));
  writeFileSync(join(folder, "owner.url"), databaseUrl({ ...server, user: "anima_owner" }, database));
  return folder;
}

/** Start the hub on a new copy of the fleet. The caller measures from `spawnedAt` and calls `stopHub`. */
export function startHub(options: HubOptions): HubSession {
  const clone = options.clone ?? false;
  const { server, database } = openFleet(options.fleet, clone);
  const token = insertToken(server, database);
  plant(server, database, options.seeds ?? []);
  const folder = hubFolder(server, database);
  const port = options.port ?? 18443;
  const hubLog = join(folder, "hub.log");
  const binary = join(options.tree, "target", "release", "anima-hub");
  const cpus = options.cpus ?? (process.platform === "linux" ? FAST_CPUS : "");
  const argv = cpus === "" ? [binary] : ["taskset", "-c", cpus, binary];
  const env = hubEnvironment(folder, join(folder, "hub.url"), options, port);
  const spawn = (): Bun.Subprocess => Bun.spawn(argv, { env, stdout: Bun.file(hubLog), stderr: Bun.file(hubLog) });
  const spawnedAt = performance.now();
  return { origin: `http://127.0.0.1:${port}`, token, database, server, process: spawn(), spawnedAt, folder, hubLog, clone, spawn };
}

/** Stop the hub process and start it again on the same database; `spawnedAt` moves to the new process. */
export async function restartHub(session: HubSession): Promise<void> {
  session.process.kill("SIGTERM");
  await session.process.exited;
  session.spawnedAt = performance.now();
  session.process = session.spawn();
}

export async function stopHub(session: HubSession, keepServer = false): Promise<void> {
  session.process.kill("SIGTERM");
  await session.process.exited;
  if (session.clone) removeClone(session.server);
  else psql(session.server, "postgres", `DROP DATABASE IF EXISTS ${session.database} WITH (FORCE);`);
  if (!keepServer && !session.clone) stopServer(session.server);
  const code = session.process.exitCode;
  if (code !== null && code !== 0 && code !== 143) {
    console.error(`bench: hub exited ${String(code)}; its log is kept in ${session.hubLog}`);
    rmSync(join(session.folder, "key"), { force: true });
    return;
  }
  rmSync(session.folder, { recursive: true, force: true });
}

export interface Answer {
  status: number;
  ms: number;
  bytes: number;
  body: unknown;
}

/** One GraphQL request, timed at the client on loopback; an empty token sends no `Authorization`. */
export async function graphql(session: Pick<HubSession, "origin" | "token">, query: string, variables: unknown = null): Promise<Answer> {
  const started = performance.now();
  const response = await fetch(`${session.origin}/graphql`, {
    method: "POST",
    headers: { "content-type": "application/json", ...(session.token === "" ? {} : { authorization: `Bearer ${session.token}` }) },
    body: JSON.stringify({ query, variables }),
  });
  const text = await response.text();
  const ms = performance.now() - started;
  return { status: response.status, ms, bytes: Buffer.byteLength(text), body: parsed(text) };
}

function parsed(text: string): unknown {
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return { text };
  }
}
