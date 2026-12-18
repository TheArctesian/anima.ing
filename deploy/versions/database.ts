// The databases of the version gates (U9), with the roles of the Compose layout
// (deploy/postgres/roles.sql), on the throwaway server of quality/bin/with-postgres.ts (R-009).
// The passwords and the vault key are made here, written only to files of mode 0600, and never printed (LOG-007).
import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { binaryDirs, findTools } from "../../quality/src/gates/postgres.ts";
import { privateFolder, run, type Outcome } from "./processes.ts";

export const ROOT = join(import.meta.dir, "..", "..");
const ROLES_SQL = join(ROOT, "deploy", "postgres", "roles.sql");

export interface Cluster {
  /** A socket folder (`?host=` of the URL) or a host name. */
  host: string;
  port: string;
  superuser: string;
  tools: string;
}

/** One empty hub setup: its database, its two URL files, its vault key and its folder. */
export interface Setup {
  database: string;
  folder: string;
  ownerUrlFile: string;
  hubUrlFile: string;
  keyFile: string;
}

export interface Passwords {
  owner: string;
  hub: string;
}

export function clusterOf(url: string | undefined, path: string): Cluster {
  if (url === undefined || url === "") throw new Error("DATABASE_URL is not set: run the version gates through quality/bin/with-postgres.ts");
  const parsed = new URL(url);
  const tools = findTools(binaryDirs(path), ["psql", "pg_dump", "pg_restore"], existsSync);
  if (tools === undefined) throw new Error("psql, pg_dump or pg_restore not found: install PostgreSQL 17 (CQ-024: a gate never skips)");
  return {
    host: parsed.searchParams.get("host") ?? parsed.hostname,
    port: parsed.port || "5432",
    superuser: decodeURIComponent(parsed.username),
    tools,
  };
}

/** The environment of psql and of the backup scripts of deploy/backup (`ANIMA_PG_LOCAL`). */
export function postgresEnvironment(cluster: Cluster, base: Record<string, string>): Record<string, string> {
  return {
    ...base,
    PATH: `${cluster.tools}:${base["PATH"] ?? ""}`,
    PGHOST: cluster.host,
    PGPORT: cluster.port,
    PGUSER: cluster.superuser,
    PGDATABASE: "postgres",
  };
}

async function psql(cluster: Cluster, args: string[], env: Record<string, string> = {}): Promise<Outcome> {
  return run([join(cluster.tools, "psql"), "-X", "-q", "-v", "ON_ERROR_STOP=1", ...args], {
    env: postgresEnvironment(cluster, { PATH: process.env["PATH"] ?? "", ...env }),
  });
}

function randomHex(bytes: number): string {
  return Buffer.from(crypto.getRandomValues(new Uint8Array(bytes))).toString("hex");
}

function secretFile(path: string, text: string): string {
  writeFileSync(path, text, { mode: 0o600 });
  return path;
}

/** Makes the three roles of roles.sql once for the cluster; it gives their passwords to no output. */
export async function installRoles(cluster: Cluster, folder: string): Promise<Passwords> {
  privateFolder(folder);
  const passwords = { owner: randomHex(32), hub: randomHex(32) };
  const env = {
    ANIMA_OWNER_PASSWORD_FILE: secretFile(join(folder, "owner_password"), passwords.owner),
    ANIMA_HUB_PASSWORD_FILE: secretFile(join(folder, "hub_password"), passwords.hub),
  };
  const made = await psql(cluster, ["-f", ROLES_SQL], env);
  if (made.code !== 0) throw new Error(`roles.sql failed: ${made.stderr.trim()}`);
  return passwords;
}

/** An empty database as `create_database` of deploy/backup/pg-access.sh makes it, with its files. */
export async function newSetup(cluster: Cluster, passwords: Passwords, database: string, folder: string): Promise<Setup> {
  if (!/^[a-z][a-z0-9_]{0,40}$/.test(database)) throw new Error(`not a database name of the gate: ${database}`);
  const made = await psql(cluster, [
    "-c", "set client_min_messages = warning",
    "-c", `drop database if exists "${database}" with (force)`,
    "-c", `create database "${database}" owner anima_owner`,
    "-c", `revoke connect, temporary on database "${database}" from public`,
    "-c", `grant connect on database "${database}" to anima_runtime`,
  ]);
  if (made.code !== 0) throw new Error(`cannot make the database ${database}: ${made.stderr.trim()}`);
  return describeSetup(cluster, passwords, database, folder);
}

/** The files of a setup whose database a restore makes (FND-016). */
export function describeSetup(cluster: Cluster, passwords: Passwords, database: string, folder: string): Setup {
  privateFolder(folder);
  const key = Buffer.from(crypto.getRandomValues(new Uint8Array(32))).toString("base64");
  return {
    database,
    folder,
    ownerUrlFile: secretFile(join(folder, "owner-url"), databaseUrl(cluster, "anima_owner", passwords.owner, database)),
    hubUrlFile: secretFile(join(folder, "hub-url"), databaseUrl(cluster, "anima_hub", passwords.hub, database)),
    keyFile: secretFile(join(folder, "anima_key"), `${key}\n`),
  };
}

/** A URL that sqlx reads: a socket folder goes in `host=`, as with-postgres.ts gives it. */
export function databaseUrl(cluster: Cluster, role: string, password: string, database: string): string {
  const user = `${encodeURIComponent(role)}:${encodeURIComponent(password)}`;
  if (cluster.host.startsWith("/")) {
    return `postgres://${user}@localhost:${cluster.port}/${database}?host=${encodeURIComponent(cluster.host)}`;
  }
  return `postgres://${user}@${cluster.host}:${cluster.port}/${database}`;
}
