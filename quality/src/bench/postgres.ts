// A throwaway PostgreSQL 17 server that the harness starts and removes, with the fleet kept as template databases.
import { existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { join } from "node:path";
import { binaryDirs, findTools } from "../gates/postgres.ts";

export const CLUSTER_DIR = process.env["ANIMA_BENCH_PG_DIR"] ?? join(homedir(), "anima-perf-run", "pg");

/** The PostgreSQL 17 tools: ANIMA_BENCH_PG_BIN, the gate's places and PATH, then the nix store. */
export function postgresTools(): string {
  const fromNix = existsSync("/nix/store")
    ? readdirSync("/nix/store").filter((name) => /^[a-z0-9]{32}-postgresql-17\.\d+$/.test(name)).map((name) => `/nix/store/${name}/bin`)
    : [];
  const explicit = process.env["ANIMA_BENCH_PG_BIN"];
  const dirs = [...(explicit ? [explicit] : []), ...binaryDirs(process.env["PATH"] ?? ""), ...fromNix];
  const found = findTools(dirs, ["initdb", "pg_ctl", "psql"], existsSync);
  if (found === undefined) throw new Error("bench: PostgreSQL 17 initdb, pg_ctl and psql not found; set ANIMA_BENCH_PG_BIN");
  return found;
}

export interface Server {
  tools: string;
  dir: string;
  socketDir: string;
  port: number;
  user: string;
  /** Only for a server that asks for one; it goes to psql in the environment. */
  password?: string;
}

/** The environment of psql for this server. */
export function clientEnvironment(server: Server): Record<string, string | undefined> {
  return server.password === undefined ? process.env : { ...process.env, PGPASSWORD: server.password };
}

function run(argv: string[], quiet = true): void {
  const done = Bun.spawnSync(argv, { stdout: quiet ? "ignore" : "inherit", stderr: "inherit", env: { ...process.env, LC_ALL: "C", LANG: "C" } });
  if (done.exitCode !== 0) throw new Error(`bench: ${argv.join(" ")} failed with exit ${done.exitCode}`);
}

function isRunning(tools: string, dir: string): boolean {
  const status = Bun.spawnSync([join(tools, "pg_ctl"), "-D", join(dir, "data"), "status"], { stdout: "ignore", stderr: "ignore" });
  return status.exitCode === 0;
}

/** Start the server of the cluster `name` (made on first use), or join it when it runs; the data stays on disk. */
export function startServer(name: string, port = 55432): Server {
  const tools = postgresTools();
  const dir = join(CLUSTER_DIR, name);
  const socketDir = join(dir, "socket");
  const user = userInfo().username;
  if (isRunning(tools, dir)) return { tools, dir, socketDir, port, user };
  if (!existsSync(join(dir, "data", "PG_VERSION"))) {
    mkdirSync(dir, { recursive: true });
    run([join(tools, "initdb"), "-D", join(dir, "data"), "-U", user, "-A", "trust", "-E", "UTF8", "--locale=C", "--no-sync"]);
  }
  mkdirSync(socketDir, { recursive: true });
  const options = [
    "-c listen_addresses=''", `-c unix_socket_directories='${socketDir}'`, `-c port=${port}`, "-c fsync=off",
    "-c synchronous_commit=off", "-c full_page_writes=off", "-c max_connections=200", "-c shared_buffers=1GB",
    "-c max_wal_size=8GB", "-c shared_preload_libraries=pg_stat_statements", "-c pg_stat_statements.track=all",
  ].join(" ");
  run([join(tools, "pg_ctl"), "-D", join(dir, "data"), "-l", join(dir, "server.log"), "-o", options, "-w", "start"]);
  return { tools, dir, socketDir, port, user };
}

/** Stop the server unless another harness process still uses it: a run database (`run_*`) or any other connection. */
export function stopServer(server: Server): void {
  if (!isRunning(server.tools, server.dir)) return;
  const others = psql(server, "postgres", `SELECT (SELECT count(*) FROM pg_database WHERE datname LIKE 'run\\_%')
    + (SELECT count(*) FROM pg_stat_activity WHERE backend_type = 'client backend' AND pid <> pg_backend_pid());`).trim();
  if (others !== "0") return;
  run([join(server.tools, "pg_ctl"), "-D", join(server.dir, "data"), "-m", "fast", "-w", "stop"]);
}

/** A copy-on-write copy of a folder (`cp -c` on APFS, `--reflink` on Linux): made in seconds, whatever its size. */
export function cloneFolder(source: string, copy: string): void {
  run(["cp", ...(process.platform === "darwin" ? ["-c", "-R", "-p"] : ["--reflink=always", "-a"]), source, copy]);
}

/** The folder name of a copy-on-write copy of a cluster. */
export function cloneCluster(name: string): string {
  const source = join(CLUSTER_DIR, name);
  if (isRunning(postgresTools(), source)) throw new Error(`bench: stop the cluster ${source} before it is cloned`);
  const copy = `${name}-copy-${process.pid}`;
  mkdirSync(join(CLUSTER_DIR, copy), { recursive: true });
  cloneFolder(join(source, "data"), join(CLUSTER_DIR, copy, "data"));
  return copy;
}

/** Stop the server of a cloned cluster and delete its files. */
export function removeClone(server: Server): void {
  if (!/-copy-\d+$/.test(server.dir)) throw new Error(`bench: ${server.dir} is not a clone`);
  if (isRunning(server.tools, server.dir)) run([join(server.tools, "pg_ctl"), "-D", join(server.dir, "data"), "-m", "immediate", "-w", "stop"]);
  rmSync(server.dir, { recursive: true, force: true });
}

export function databaseUrl(server: Server, database: string): string {
  return `postgres://${encodeURIComponent(server.user)}@localhost:${server.port}/${database}?host=${encodeURIComponent(server.socketDir)}`;
}

/** Run SQL with psql against one database; returns stdout (tuples only, unaligned). */
export function psql(server: Server, database: string, sql: string, variables: Record<string, string | number> = {}): string {
  const vars = Object.entries(variables).flatMap(([key, value]) => ["-v", `${key}=${value}`]);
  const done = Bun.spawnSync(
    [join(server.tools, "psql"), "-X", "-q", "-At", "-v", "ON_ERROR_STOP=1", ...vars, "-h", server.socketDir, "-p", String(server.port), "-U", server.user, "-d", database],
    { stdin: Buffer.from(sql), stdout: "pipe", stderr: "pipe", env: clientEnvironment(server) },
  );
  if (done.exitCode !== 0) throw new Error(`bench: psql failed: ${done.stderr.toString()}`);
  return done.stdout.toString();
}

