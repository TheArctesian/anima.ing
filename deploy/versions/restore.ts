// The release gate of FND-016 (R-636): a backup that the previous release made comes back on the
// candidate in an empty setup, for the Compose layout (a dump of backup.sh) and for the layout of
// anima-local-hub (a copy of ROL-054). The candidate migrates it, starts and answers health.
import { closeSync, copyFileSync, existsSync, openSync, renameSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deviceNames } from "./api.ts";
import { describeSetup, postgresEnvironment, type Setup } from "./database.ts";
import { CHECKS, type GateRun } from "./gates.ts";
import { healthy, migrate, startHub } from "./hub.ts";
import { privateFolder, run, tail, until, type Outcome } from "./processes.ts";
import { program, type Programs } from "./programs.ts";
import { signInAs } from "./operator.ts";
import { checked, FIRST_DEVICE, message, type PreviousDatabase } from "./rolling.ts";

const RESTORED_DATABASE = "versions_restored";
const LOCAL_HUB_LIMIT_MS = 180_000;
const POSTGRES_TREES = ["/usr/lib/postgresql/17", "/opt/homebrew/opt/postgresql@17", "/usr/local/opt/postgresql@17"];

/** The relay of anima-link is not part of the gate: this stand-in only says that it is ready. */
const LINK = `#!/bin/sh
trap 'exit 0' TERM
echo 'time=2026-12-17T00:00:00Z level=INFO msg="the hub link is ready" relay=stand-in devices=0' >&2
while :; do sleep 0.1; done
`;

export type TakenDump = { path: string; database: PreviousDatabase } | { failure: string };

function script(programs: Programs, name: string): string {
  return join(programs.backup, name);
}

function backupEnvironment(gate: GateRun, database: string, extra: Record<string, string>): Record<string, string> {
  return postgresEnvironment(gate.cluster, {
    PATH: process.env["PATH"] ?? "/usr/bin:/bin",
    LANG: "C",
    HOME: gate.folder,
    ANIMA_PG_LOCAL: "1",
    ANIMA_DB_NAME: database,
    ANIMA_DB_SUPERUSER: gate.cluster.superuser,
    ...extra,
  });
}

/** backup.sh of the previous release, on its database while its hub serves (FND-016). */
export async function backup(gate: GateRun, database: PreviousDatabase): Promise<TakenDump> {
  const folder = privateFolder(join(gate.folder, "backups"));
  const made = await backupScript(gate.previous, "backup.sh", [], backupEnvironment(gate, database.setup.database, { ANIMA_BACKUP_DIR: folder }));
  const path = made.stdout.trim().split("\n").at(-1) ?? "";
  if (made.code !== 0 || !existsSync(path)) return { failure: `backup.sh of the previous release ${gate.previous.version} failed (exit ${made.code}): ${made.stderr.trim()}` };
  return { path, database };
}

function backupScript(programs: Programs, name: string, args: string[], env: Record<string, string>): Promise<Outcome> {
  return run(["bash", script(programs, name), ...args], { env });
}

/** FND-016, Compose layout: restore.sh and migrate of the candidate, on the key of the source setup. */
export async function restoreDump(gate: GateRun, taken: TakenDump): Promise<void> {
  await checked(gate, CHECKS.dump, async () => {
    if ("failure" in taken) throw new Error(taken.failure);
    const setup: Setup = describeSetup(gate.cluster, gate.passwords, RESTORED_DATABASE, join(gate.folder, "restored"));
    // The vault key is part of the backup of the operator (deploy/backup/README.md): the same file.
    copyFileSync(taken.database.setup.keyFile, setup.keyFile);
    const restored = await backupScript(gate.candidate, "restore.sh", ["--yes", taken.path], backupEnvironment(gate, RESTORED_DATABASE, {}));
    if (restored.code !== 0) throw new Error(`restore.sh of the candidate refused the dump of the previous release (exit ${restored.code}): ${restored.stderr.trim()}`);
    const migrated = await migrate(gate.candidate, setup);
    if (migrated.code !== 0) throw new Error(`the candidate did not migrate the restored dump (exit ${migrated.code}): ${migrated.stderr.trim()}`);
    const hub = await startHub(gate.candidate, setup, "restored");
    try {
      const session = await signInAs(hub.listen, taken.database.operator);
      if (!(await deviceNames(session)).includes(FIRST_DEVICE)) throw new Error(`the restored hub does not read the device "${FIRST_DEVICE}"`);
    } finally {
      await hub.serving.stop();
    }
  });
}

function postgresTree(): string | undefined {
  const named = process.env["ANIMA_POSTGRES_TREE"];
  return [...(named === undefined || named === "" ? [] : [named]), ...POSTGRES_TREES].find((tree) => existsSync(join(tree, "bin", "initdb")));
}

/** The programs folder of a local hub: the four programs of one side and the stand-in link. */
function programsFolder(programs: Programs, folder: string): string {
  privateFolder(folder);
  for (const name of ["anima-local-hub", "anima-hub", "anima-database", "anima-gateway"] as const) {
    symlinkSync(program(programs, name), join(folder, name));
  }
  writeFileSync(join(folder, "anima-link"), LINK, { mode: 0o700 });
  return folder;
}

interface LocalHub {
  base: string;
  tree: string;
}

function root(local: LocalHub): string {
  return join(local.base, "root");
}

function localCommand(programs: Programs, local: LocalHub, command: string[]): string[] {
  return [program(programs, "anima-local-hub"), ...command, "--root", root(local), "--socket-folder", join(local.base, "s")];
}

/** Runs the local hub of `programs` until it says `ready`, then calls `serving` and stops it. */
async function runLocal(programs: Programs, local: LocalHub, serving: () => Promise<void>): Promise<void> {
  const log = join(local.base, `local-hub-${programs.side}.log`);
  const out = openSync(log, "a", 0o600);
  const argv = [...localCommand(programs, local, ["run"]), "--tree", local.tree, "--listen", "127.0.0.1:0", "--programs", programsFolder(programs, join(local.base, `programs-${programs.side}`))];
  const child = Bun.spawn(argv, { env: { HOME: local.base }, stdin: "ignore", stdout: "pipe", stderr: out });
  closeSync(out);
  const logs = (): string => [log, ...["anima-database.log", "anima-hub.log"].map((name) => join(root(local), "log", name))].map((each) => `--- ${each}\n${tail(each)}`).join("\n");
  try {
    const reader = child.stdout.getReader();
    const ready = (async () => {
      let text = "";
      for (;;) {
        const { value, done } = await reader.read();
        if (done) return false;
        text += new TextDecoder().decode(value);
        if (text.split("\n").includes("ready")) return true;
      }
    })();
    const said = await Promise.race([ready, Bun.sleep(LOCAL_HUB_LIMIT_MS).then(() => false)]);
    if (!said) throw new Error(`the ${programs.side} local hub ${programs.version} did not say ready within ${LOCAL_HUB_LIMIT_MS / 1000} s\n${logs()}`);
    await serving();
  } catch (error) {
    throw new Error(`${message(error)}\n${logs()}`, { cause: error });
  } finally {
    child.kill("SIGTERM");
    await child.exited;
  }
}

async function localStep(programs: Programs, local: LocalHub, command: string[], what: string): Promise<Outcome> {
  const done = await run(localCommand(programs, local, command), { env: { HOME: local.base } });
  if (done.code !== 0) throw new Error(`${what} (exit ${done.code}): ${done.stderr.trim()}`);
  return done;
}

/** FND-016 with ROL-054: a copy of the stopped previous local hub, checked and started by the candidate. */
export async function restoreCopy(gate: GateRun): Promise<void> {
  await checked(gate, CHECKS.copy, async () => {
    const tree = postgresTree();
    if (tree === undefined) throw new Error("no PostgreSQL 17 tree with initdb: install postgresql-17 or set ANIMA_POSTGRES_TREE (CQ-024: a gate never skips)");
    const local: LocalHub = { base: privateFolder(join(gate.folder, "c")), tree };
    await runLocal(gate.previous, local, () => Promise.resolve());
    const copy = join(local.base, "copy");
    await localStep(gate.previous, local, ["copy", "--tree", local.tree, "--to", copy], `anima-local-hub copy of the previous release ${gate.previous.version} failed`);
    const checkCopy = [program(gate.candidate, "anima-local-hub"), "check-copy", copy, "--tree", tree];
    const verified = await run(checkCopy, { env: { HOME: local.base } });
    if (verified.code !== 0) throw new Error(`anima-local-hub check-copy of the candidate refused the copy of the previous release (exit ${verified.code}): ${verified.stderr.trim()}`);
    // The database files name the socket folder, so the restored hub runs at the same root.
    renameSync(root(local), join(local.base, "root of the previous release"));
    renameSync(join(copy, "root"), root(local));
    await runLocal(gate.candidate, local, async () => {
      const status = await localStep(gate.candidate, local, ["status"], "anima-local-hub status of the candidate failed");
      const address = (JSON.parse(status.stdout) as { hub?: unknown }).hub;
      if (typeof address !== "string") throw new Error(`anima-local-hub status of the candidate names no hub: ${status.stdout.trim()}`);
      await until("the candidate local hub answers anima-hub health", 60_000, async () => ((await healthy(gate.candidate, address)) ? true : undefined));
    });
  });
}
