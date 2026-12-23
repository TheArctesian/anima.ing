// One database of `anima-database`, the program that the desktop application carries: its folders, its start, its end and its logins.
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { valueOf } from "../arguments.ts";
import { commitOf } from "../count/tree.ts";
import { cloneFolder, CLUSTER_DIR, postgresTools, psql, type Server } from "../postgres.ts";
import { releaseBinary } from "../processes.ts";
import { BenchError } from "../hub/runs.ts";

/** The database root that `carried-fleet` makes: a cluster of the carried server that holds the small fleet. */
export const FLEET_ROOT = join(CLUSTER_DIR, "carried-fleet");
const DATABASE = "anima";
const RECOVERED = "recovered after an unclean stop";

export interface Place {
  program: string;
  root: string;
  /** Short, because a Unix socket path holds 103 bytes. */
  socketDir: string;
}

export interface Serving {
  place: Place;
  process: Bun.Subprocess<"ignore", "pipe", "pipe">;
  /** From the spawn of `serve` to its line `ready`. */
  readyMs: number;
}

export interface CarriedContext {
  tree: string;
  commit: string;
  program: string;
}

export function carriedContext(root: string, args: string[]): CarriedContext {
  const tree = valueOf(args, "--tree") ?? root;
  const program = releaseBinary(tree, "anima-database");
  if (!existsSync(program)) throw new BenchError(`no release anima-database in ${tree}/target/release`);
  return { tree, commit: commitOf(tree, "HEAD"), program };
}

export function placeAt(context: CarriedContext, root: string): Place {
  return { program: context.program, root, socketDir: mkdtempSync(join(tmpdir(), "anima-pg-bench-")) };
}

/** A place whose root is not there yet. */
export function emptyPlace(context: CarriedContext): Place {
  return placeAt(context, join(CLUSTER_DIR, `carried-run-${process.pid}`));
}

/** A place on a copy-on-write copy of the fleet root, so that a run changes nothing for the next one. */
export function copyOfFleet(context: CarriedContext): Place {
  requireFleet();
  const place = emptyPlace(context);
  cloneFolder(FLEET_ROOT, place.root);
  // The copy itself must be on the disk, or the first flush of the server pays for it.
  Bun.spawnSync(["sync"]);
  return place;
}

export function requireFleet(): void {
  if (!existsSync(join(FLEET_ROOT, "cluster", "PG_VERSION"))) throw new BenchError("the carried fleet is not made: bench.ts carried-fleet");
}

export function commandLine(place: Place, command: string, ...operands: string[]): string[] {
  return [place.program, command, ...operands, "--tree", dirname(postgresTools()), "--root", place.root, "--socket-folder", place.socketDir];
}

async function firstLine(stream: ReadableStream<Uint8Array>): Promise<string> {
  const reader = stream.getReader();
  const decoder = new TextDecoder();
  let text = "";
  while (!text.includes("\n")) {
    const { done, value } = await reader.read();
    if (done) break;
    text += decoder.decode(value, { stream: true });
  }
  reader.releaseLock();
  return text.trim();
}

export async function serve(place: Place): Promise<Serving> {
  const spawnedAt = performance.now();
  const process = Bun.spawn(commandLine(place, "serve"), { stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const line = await firstLine(process.stdout);
  const readyMs = performance.now() - spawnedAt;
  if (line !== "ready") throw new BenchError(`serve printed "${line}" and not ready: ${await new Response(process.stderr).text()}`);
  return { place, process, readyMs };
}

/** What `serve` wrote to its standard error; read it after the process ended. */
async function complaints(serving: Serving): Promise<string> {
  return new Response(serving.process.stderr).text();
}

/** SIGTERM to the exit of `serve`; the shutdown must be clean and the start must have recovered just when `recovered` says so. */
export async function terminate(serving: Serving, recovered: boolean): Promise<number> {
  const started = performance.now();
  serving.process.kill("SIGTERM");
  const code = await serving.process.exited;
  const ms = performance.now() - started;
  const said = await complaints(serving);
  if (code !== 0) throw new BenchError(`serve ended with ${code}: ${said}`);
  if (existsSync(join(serving.place.root, "cluster", "postmaster.pid"))) throw new BenchError("a server is left on the cluster");
  if (said.includes(RECOVERED) !== recovered) throw new BenchError(`this start ${recovered ? "did not recover" : "recovered"}: ${said}`);
  return ms;
}

export function serverPid(place: Place): number | undefined {
  const file = join(place.root, "cluster", "postmaster.pid");
  return existsSync(file) ? Number(readFileSync(file, "utf8").split("\n")[0]) : undefined;
}

function isAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

/** SIGKILL to `serve` and to every process of its own server, as a power cut leaves the files. */
export async function killAll(serving: Serving): Promise<void> {
  const server = serverPid(serving.place);
  if (server === undefined) throw new BenchError("the server left no postmaster.pid");
  const children = Bun.spawnSync(["pgrep", "-P", String(server)]).stdout.toString().trim().split("\n").filter((pid) => pid !== "").map(Number);
  serving.process.kill("SIGKILL");
  for (const pid of [server, ...children]) if (isAlive(pid)) process.kill(pid, "SIGKILL");
  await serving.process.exited;
  while ([server, ...children].some(isAlive)) await Bun.sleep(5);
}

/** When the server's log last said `text`, in milliseconds since 1970. */
export function loggedAt(place: Place, text: string): number {
  const line = readFileSync(join(place.root, "server.log"), "utf8").split("\n").findLast((candidate) => candidate.includes(text));
  if (line === undefined) throw new BenchError(`the server's log does not hold "${text}"`);
  return Date.parse(`${line.slice(0, 23).replace(" ", "T")}Z`);
}

/** When `initdb` had ended: the access rules are the next file that is written. */
export function clusterMadeAt(place: Place): number {
  return statSync(join(place.root, "cluster", "pg_hba.conf")).mtimeMs;
}

/** The database as psql sees it, signed in as `anima_owner` or `anima_hub` with the URL file that `serve` wrote. */
export function signedIn(place: Place, role: "owner" | "hub"): Server & { database: string } {
  const url = new URL(readFileSync(join(place.root, "urls", `${role}.url`), "utf8").trim());
  return { tools: postgresTools(), dir: place.root, socketDir: place.socketDir, port: 5432, user: url.username, password: url.password, database: DATABASE };
}

/** A role's URL file for the socket folder of this run; the one that `serve` wrote keeps the folder of the run that made the root. */
export function urlFileOf(place: Place, role: "owner" | "hub"): string {
  const url = new URL(readFileSync(join(place.root, "urls", `${role}.url`), "utf8").trim());
  url.searchParams.set("host", place.socketDir);
  const file = join(place.socketDir, `${role}.url`);
  writeFileSync(file, url.href, { mode: 0o600 });
  return file;
}

/** The database as the superuser of the cluster sees it; the socket lets in the user of the computer that made it. */
export function asSuperuser(place: Place): Server {
  return { tools: postgresTools(), dir: place.root, socketDir: place.socketDir, port: 5432, user: "anima_super" };
}

/** An empty hub database in place of the one that is there, with the owner and the grants of crates/anima-database/src/roles.rs. */
export function emptyDatabase(place: Place): void {
  psql(asSuperuser(place), "postgres", `DROP DATABASE IF EXISTS ${DATABASE} WITH (FORCE);
    CREATE DATABASE ${DATABASE} OWNER anima_owner;
    REVOKE CONNECT, TEMPORARY ON DATABASE ${DATABASE} FROM PUBLIC;
    GRANT CONNECT ON DATABASE ${DATABASE} TO anima_runtime;`);
}

/** End what still runs on the place, and delete its socket folder and, for a root of one run, the root. */
export function leave(place: Place): void {
  const server = serverPid(place);
  if (server !== undefined && isAlive(server)) {
    Bun.spawnSync([join(postgresTools(), "pg_ctl"), "-D", join(place.root, "cluster"), "-m", "fast", "-w", "stop"]);
  }
  rmSync(place.socketDir, { recursive: true, force: true });
  if (place.root !== FLEET_ROOT) rmSync(place.root, { recursive: true, force: true });
}

/** Run `body` on a place and leave nothing of it behind, also after an error or a Ctrl-C. */
export async function onPlace(place: Place, body: (place: Place) => Promise<void>): Promise<number> {
  const leaveOnExit = (): void => leave(place);
  process.on("exit", leaveOnExit);
  try {
    await body(place);
    return 0;
  } catch (error) {
    if (!(error instanceof BenchError)) throw error;
    console.error(`bench: ${error.message}`);
    return 1;
  } finally {
    process.off("exit", leaveOnExit);
    leave(place);
  }
}
