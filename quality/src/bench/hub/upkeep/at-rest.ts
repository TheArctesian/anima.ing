// What the hub and its database use while nobody asks the hub anything: the background loops alone.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Server } from "../../postgres.ts";
import { processorMs } from "../../processes.ts";
import type { HubSession } from "../session.ts";
import { readStatements, resetStatements, type StatementRow } from "../statements.ts";

export interface Rest {
  hubMs: number;
  databaseMs: number;
  seconds: number;
  statements: number;
  statementMs: number;
  rows: StatementRow[];
}
/** The server and its processes that live now; one that ended takes its time with it. */
function databaseProcesses(server: Server): number[] {
  const main = Number(readFileSync(join(server.dir, "data", "postmaster.pid"), "utf8").split("\n")[0]);
  const children = Bun.spawnSync(["pgrep", "-P", String(main)]).stdout.toString().trim().split("\n");
  return [main, ...children.filter((line) => line !== "").map(Number)];
}
/** Statements with the most time first, as `ms in calls: text` (pure). */
export function slowest(rows: StatementRow[], count: number): string {
  return [...rows].sort((a, b) => b.ms - a.ms).slice(0, count).map((row) => `${row.ms.toFixed(0)} ms in ${row.calls}x ${row.query}`).join(" || ");
}
export async function atRest(hub: HubSession, seconds: number): Promise<Rest> {
  resetStatements(hub.server, hub.database);
  const started = performance.now();
  const before = { hub: processorMs([hub.process.pid]), database: processorMs(databaseProcesses(hub.server)) };
  await Bun.sleep(seconds * 1000);
  const hubMs = processorMs([hub.process.pid]) - before.hub;
  const databaseMs = processorMs(databaseProcesses(hub.server)) - before.database;
  const measured = (performance.now() - started) / 1000;
  const rows = readStatements(hub.server, hub.database);
  return {
    hubMs, databaseMs, seconds: measured, rows,
    statements: rows.reduce((total, row) => total + row.calls, 0),
    statementMs: rows.reduce((total, row) => total + row.ms, 0),
  };
}
