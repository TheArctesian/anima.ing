// D6 to D8: a backup of the small fleet, its restore into an empty database, and the check of the cluster for damage.
import { existsSync, mkdirSync, renameSync, statSync } from "node:fs";
import { join } from "node:path";
import type { Command } from "../command.ts";
import { BenchError } from "../hub/runs.ts";
import { CLUSTER_DIR, psql } from "../postgres.ts";
import { carriedContext, commandLine, copyOfFleet, emptyDatabase, FLEET_ROOT, onPlace, placeAt, requireFleet, serve, signedIn, terminate, type Place } from "./place.ts";
import { report } from "./report.ts";

/** A backup of the fleet that the restores share; delete it when the migrations or the fleet change. */
const KEPT_BACKUP = join(CLUSTER_DIR, "carried-fleet-backup", "anima.dump");

function clockOf(command: string): { start: string; stop: string; where: string } {
  return { start: `performance.now() just before the spawn of \`anima-database ${command}\``, stop: "the process ended with 0", where: "the harness (bun)" };
}

/** Run one command to its end; returns its time and what it printed. */
function timed(place: Place, command: string, ...operands: string[]): { ms: number; said: string } {
  const started = performance.now();
  const done = Bun.spawnSync(commandLine(place, command, ...operands), { stdout: "pipe", stderr: "pipe" });
  const ms = performance.now() - started;
  if (done.exitCode !== 0) throw new BenchError(`anima-database ${command} ended with ${done.exitCode}: ${done.stderr.toString()}`);
  return { ms, said: done.stdout.toString().trim() };
}

/** Rows of the largest tables, counted, and the bytes of the database. */
function contents(place: Place): { rows: number; database_bytes: number } {
  const owner = signedIn(place, "owner");
  const [rows, bytes] = psql(owner, owner.database, `SELECT (SELECT count(*) FROM metrics.minute) + (SELECT count(*) FROM metrics.samples)
    + (SELECT count(*) FROM checks.uptime_minute) + (SELECT count(*) FROM checks.heartbeats), pg_database_size(current_database());`).trim().split("|").map(Number);
  return { rows: rows ?? 0, database_bytes: bytes ?? 0 };
}

/** D6: `anima-database backup` of the small fleet, on the fleet itself, which a backup only reads. */
export const backup: Command = (root, args) => {
  requireFleet();
  const context = carriedContext(root, args);
  return onPlace(placeAt(context, FLEET_ROOT), async (place) => {
    const serving = await serve(place);
    const file = join(place.socketDir, "anima.dump");
    const { ms } = timed(place, "backup", file);
    const counts = { file_bytes: statSync(file).size, ...contents(place) };
    await terminate(serving, false);
    report(context, [ms], { metric: "d6-backup", name: "database_backup", clock: clockOf("backup"), counts, notes: ["nothing else reads or writes the database"] });
  });
};

async function keptBackup(root: string, args: string[]): Promise<void> {
  if (existsSync(KEPT_BACKUP)) return;
  const made = await onPlace(placeAt(carriedContext(root, args), FLEET_ROOT), async (place) => {
    const serving = await serve(place);
    const file = join(place.socketDir, "anima.dump");
    timed(place, "backup", file);
    await terminate(serving, false);
    mkdirSync(join(CLUSTER_DIR, "carried-fleet-backup"), { recursive: true });
    renameSync(file, KEPT_BACKUP);
  });
  if (made !== 0) throw new BenchError("the backup for the restores could not be made");
}

/** D7: `anima-database restore` of the kept backup into a database that was just dropped and made again. */
export const restore: Command = async (root, args) => {
  requireFleet();
  const context = carriedContext(root, args);
  await keptBackup(root, args);
  return onPlace(copyOfFleet(context), async (place) => {
    const serving = await serve(place);
    const before = contents(place);
    emptyDatabase(place);
    const { ms } = timed(place, "restore", KEPT_BACKUP);
    const after = contents(place);
    if (after.rows !== before.rows) throw new BenchError(`the restore holds ${after.rows} rows and the fleet ${before.rows}`);
    await terminate(serving, false);
    report(context, [ms], {
      metric: "d7-restore", name: "database_restore", clock: clockOf("restore"),
      counts: { file_bytes: statSync(KEPT_BACKUP).size, ...after }, notes: ["the counted rows are those of the fleet"],
    });
  });
};

/** D8: `anima-database verify` on a copy, because the check adds an extension to each database. */
export const verify: Command = (root, args) => {
  const context = carriedContext(root, args);
  return onPlace(copyOfFleet(context), async (place) => {
    const serving = await serve(place);
    // Reads the largest tables, so that the run does not depend on what the copy left in the page cache.
    const counts = contents(place);
    const { ms, said } = timed(place, "verify");
    if (said !== "sound") throw new BenchError(`verify said "${said}"`);
    await terminate(serving, false);
    report(context, [ms], { metric: "d8-verify", name: "database_verify", clock: clockOf("verify"), counts, notes: ["the indexes come from the disk of the copy, or from the page cache"] });
  });
};
