// The update of a hub with its machines, version by version, on one database (ROL-034, ROL-037,
// ROL-064, ROL-069, ROL-070): the previous release serves with its daemon, the candidate migrates
// while it serves, then each mixed pair of hub and daemon must work.
import { join } from "node:path";
import { addDevice, addSite, at, deviceNames, enrolmentCode, pushes, type Session } from "./api.ts";
import { probe, refusal } from "./answers.ts";
import { daemonLog, runAgain, startDaemon, stopDaemon, type Daemon } from "./daemon.ts";
import { newSetup, type Setup } from "./database.ts";
import { CHECKS, type Check, type GateRun } from "./gates.ts";
import { healthy, migrate, startHub, type Hub } from "./hub.ts";
import { createOperator, signInAs, type Operator } from "./operator.ts";
import { stopEach, tail, until } from "./processes.ts";
import type { Programs } from "./programs.ts";

const OPERATOR = "gate";
export const FIRST_DEVICE = "previous daemon before the update";
const PUSH_LIMIT_MS = 120_000;
const PROBE_EVERY_MS = 20;

interface Fleet {
  run: GateRun;
  setup: Setup;
  session: Session;
  siteId: string;
  /** The hub that serves now; the link of each daemon reaches it for each new connection. */
  hub: Hub | undefined;
  daemons: Daemon[];
}

interface Machine {
  deviceId: string;
  daemon: Daemon;
}

/** What the restore of FND-016 takes from this part: the previous database and its operator. */
export interface PreviousDatabase {
  setup: Setup;
  operator: Operator;
}

export function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Runs `step`; a throw is the failure of `check`. */
export async function checked(run: GateRun, check: Check, step: () => Promise<void>): Promise<boolean> {
  try {
    await step();
    run.report(check);
    return true;
  } catch (error) {
    run.report(check, message(error));
    return false;
  }
}

function serving(fleet: Fleet): Hub {
  if (fleet.hub === undefined) throw new Error("no hub serves");
  return fleet.hub;
}

async function switchTo(fleet: Fleet, programs: Programs, name: string): Promise<Hub> {
  await fleet.hub?.serving.stop();
  fleet.hub = undefined;
  const hub = await startHub(programs, fleet.setup, name);
  fleet.hub = hub;
  fleet.session = at(fleet.session, hub.listen);
  return hub;
}

/** A new device with a new daemon of `programs`, enrolled through the hub that serves (MET-012). */
async function addMachine(fleet: Fleet, programs: Programs, name: string): Promise<Machine> {
  const deviceId = await addDevice(fleet.session, fleet.siteId, name);
  const code = await enrolmentCode(fleet.session, deviceId);
  const device = fleet.daemons.length + 1;
  const daemon = await startDaemon(programs, join(fleet.run.folder, `d${device}`), { device, hubSocket: () => fleet.hub?.linkSocket }, code);
  fleet.daemons.push(daemon);
  return { deviceId, daemon };
}

/** The hub shows the version of the daemon from a push that it accepted now (ROL-029, MET-018). */
async function pushAccepted(fleet: Fleet, machine: Machine): Promise<void> {
  const hub = serving(fleet);
  const { daemon } = machine;
  const what = `the ${hub.programs.side} hub ${hub.programs.version} shows a new push of the ${daemon.programs.side} daemon ${daemon.programs.version}`;
  try {
    await until(what, PUSH_LIMIT_MS, async () => {
      const ended = daemon.serving.ended();
      if (ended !== undefined) throw new Error(`the daemon ended with ${ended}`);
      const seen = await pushes(fleet.session, machine.deviceId);
      return seen.version === daemon.programs.version && !seen.stale ? true : undefined;
    });
  } catch (error) {
    throw new Error(`${message(error)}\n${daemonLog(daemon)}\n--- ${hub.serving.log}\n${tail(hub.serving.log)}`, { cause: error });
  }
}

/** The previous release on an empty database, with one machine of its own version that pushes. */
async function previousFleet(run: GateRun): Promise<{ fleet: Fleet; first: Machine; operator: Operator }> {
  const setup = await newSetup(run.cluster, run.passwords, "versions_rolling", join(run.folder, "rolling"));
  const migrated = await migrate(run.previous, setup);
  if (migrated.code !== 0) throw new Error(`the previous hub ${run.previous.version} did not migrate an empty database: ${migrated.stderr.trim()}`);
  const operator = await createOperator(run.previous, setup, OPERATOR);
  const hub = await startHub(run.previous, setup, "previous-1");
  const session = await signInAs(hub.listen, operator);
  const fleet: Fleet = { run, setup, session, siteId: await addSite(session), hub, daemons: [] };
  const first = await addMachine(fleet, run.previous, FIRST_DEVICE);
  await pushAccepted(fleet, first);
  return { fleet, first, operator };
}

/** ROL-069: the candidate migrates while the previous hub serves; true when the database is migrated. */
async function migrateWhileServing(fleet: Fleet): Promise<boolean> {
  let migrated = false;
  await checked(fleet.run, CHECKS.migration, async () => {
    const hub = serving(fleet);
    const answers = probe(() => deviceNames(fleet.session), PROBE_EVERY_MS);
    const outcome = await migrate(fleet.run.candidate, fleet.setup);
    // The answers just after the migration count too: its locks end with its last transaction.
    await Bun.sleep(1000);
    const counted = await answers.stop();
    migrated = outcome.code === 0;
    if (!migrated) throw new Error(`the candidate migration failed while the previous hub served (exit ${outcome.code}): ${outcome.stderr.trim()}`);
    const refused = refusal(counted);
    if (refused !== undefined) throw new Error(refused);
    if (!(await healthy(hub.programs, hub.listen))) throw new Error("the previous hub does not answer health after the migration");
    console.log(`versions: ${counted.count} answers of the previous hub during the migration, the slowest ${counted.slowestMs} ms`);
  });
  return migrated;
}

/** ROL-034 and both pairs of ROL-037 on the migrated database, then the way back of ROL-070. */
async function mixedPairs(fleet: Fleet, first: Machine): Promise<void> {
  const { run } = fleet;
  await checked(run, CHECKS.previousHub, async () => {
    await pushAccepted(fleet, await addMachine(fleet, run.candidate, "candidate daemon on the previous hub"));
  });
  await checked(run, CHECKS.previousStarts, async () => {
    await switchTo(fleet, run.previous, "previous-2");
    const names = await deviceNames(fleet.session);
    if (!names.includes(FIRST_DEVICE)) throw new Error(`the previous hub does not read the device "${FIRST_DEVICE}"`);
    await pushAccepted(fleet, await addMachine(fleet, run.previous, "previous daemon after the update"));
  });
  await checked(run, CHECKS.candidateHub, async () => {
    // The daemon that the previous hub enrolled stops, so that its next push is one the candidate takes.
    await first.daemon.serving.stop();
    await switchTo(fleet, run.candidate, "candidate");
    await until("the hub marks the first device as stale", 60_000, async () => ((await pushes(fleet.session, first.deviceId)).stale ? true : undefined));
    runAgain(first.daemon);
    await pushAccepted(fleet, first);
    await pushAccepted(fleet, await addMachine(fleet, run.previous, "previous daemon on the candidate hub"));
  });
  await checked(run, CHECKS.previousAgain, async () => {
    await fleet.hub?.serving.stop();
    fleet.hub = undefined;
    const migrated = await migrate(run.previous, fleet.setup);
    if (migrated.code !== 0) throw new Error(`anima-hub migrate of the previous release refused the migrated database (exit ${migrated.code}): ${migrated.stderr.trim()}`);
    await switchTo(fleet, run.previous, "previous-3");
  });
}

/**
 * The checks of the rolling update. `dump` takes the backup of the previous release while it
 * serves, before the candidate migrates (FND-016). A fixture that fails fails each check.
 */
export async function rolling(run: GateRun, dump: (database: PreviousDatabase) => Promise<void>): Promise<void> {
  let fleet: Fleet | undefined;
  try {
    const previous = await previousFleet(run);
    fleet = previous.fleet;
    await dump({ setup: fleet.setup, operator: previous.operator });
    if (await migrateWhileServing(fleet)) await mixedPairs(fleet, previous.first);
  } catch (error) {
    for (const check of [CHECKS.migration, CHECKS.previousStarts, CHECKS.previousHub, CHECKS.candidateHub, CHECKS.previousAgain]) {
      run.report(check, `the previous release did not serve with its daemon: ${message(error)}`);
    }
  } finally {
    // Each hub and daemon of this part, also one that a failed start left: the restore needs none.
    await stopEach();
    for (const daemon of fleet?.daemons ?? []) await stopDaemon(daemon);
  }
}
