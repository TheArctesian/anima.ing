// G19: daemons that wait for commands to their agents, with nothing for them: what one minute of open polls costs the hub and its database
// more than the hub at rest just before. Use it on `--fleet fleet_empty`, so that no check runs beside it.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { enroller } from "../ingest.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { atRest, slowest, type Rest } from "../upkeep/at-rest.ts";
import { keyOffer, newDeviceKey } from "./device-key.ts";
import { poll, type RemoteDaemon } from "./remote-daemon.ts";

const DAEMONS = [1, 20];
/** Between the first polls of two daemons: the hub lets one address sign in only two at a time, and here all have the same one. */
const APART_MS = 100;
/** Time for the first look of each poll, which also writes that the daemon asks. */
const LEAD_MS = 3000;

async function daemonsOf(hub: HubSession, count: number): Promise<RemoteDaemon[]> {
  const enrol = await enroller(hub);
  const daemons: RemoteDaemon[] = [];
  for (let i = 0; i < count; i++) {
    const key = newDeviceKey();
    daemons.push({ hub, key, enrolled: await enrol((code) => keyOffer(key, code)) });
  }
  return daemons;
}
interface Watched {
  rest: Rest;
  /** Polls that were answered in the time: each ends after 25 s. */
  answered: number;
}
/** The use of the hub while each of `daemons` holds one poll open, and a new one as soon as it ends. */
async function whilePolling(hub: HubSession, daemons: RemoteDaemon[], seconds: number): Promise<Watched> {
  let [polling, answered] = [true, 0];
  const loops = daemons.map(async (daemon, i) => {
    await Bun.sleep(i * APART_MS);
    while (polling) {
      if ((await poll(daemon)) !== null) throw new BenchError("a daemon got a command that nobody sent");
      answered++;
    }
  });
  const all = Promise.all(loops);
  const stopped = all.then(() => { throw new BenchError("the daemons stopped asking"); });
  const rest = await Promise.race([Bun.sleep(LEAD_MS).then(() => atRest(hub, seconds)), stopped]);
  const during = answered;
  polling = false;
  await stopped.catch(() => undefined);
  return { rest, answered: during };
}
export const commandPolls: Command = async (root, args) => {
  const context = benchContext(root, args, 18466);
  const seconds = numberOf(args, "--seconds", 30);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 10_000));
    const daemons = await daemonsOf(hub, Math.max(...DAEMONS));
    const before = await atRest(hub, seconds);
    for (const count of DAEMONS) {
      const { rest, answered } = await whilePolling(hub, daemons.slice(0, count), seconds);
      const added = (of: (one: Rest) => number): number => (of(rest) / rest.seconds - of(before) / before.seconds) * 60;
      const [hubMs, databaseMs, statements, statementMs] = [added((one) => one.hubMs), added((one) => one.databaseMs), added((one) => one.statements), added((one) => one.statementMs)];
      if (statements <= 0) throw new BenchError(`${count} open polls ran no statement`);
      const name = `CommandPoll.${count}`;
      record({
        metric: `g19-command-poll.${name}`, commit: context.commit, unit: "ms",
        clock: {
          start: "the processor time of the hub and of the processes of its database, from ps",
          stop: `the same after ${seconds} s, for each minute, without that of the hub at rest in as much time, measured first`,
          where: `${count} stand-in daemons, each with one signed long poll open (/work/v1/commands) and nothing queued`,
        },
        samples: [hubMs + databaseMs],
        counts: { run, fleet: context.fleet, daemons: count, seconds, polls_answered: answered, hub_ms: hubMs, database_ms: databaseMs, statements, statement_ms: statementMs, slowest: slowest(rest.rows, 10) },
        notes: ["ps counts in steps of 10 ms on macOS"],
      });
      console.log(`METRIC ${name}.cpu ${(hubMs + databaseMs).toFixed(1)} ms`);
      console.log(`METRIC ${name}.cpu.each ${((hubMs + databaseMs) / count).toFixed(1)} ms`);
      console.log(`METRIC ${name}.cpu.hub ${hubMs.toFixed(1)} ms`);
      console.log(`METRIC ${name}.cpu.database ${databaseMs.toFixed(1)} ms`);
      console.log(`METRIC ${name}.statements ${statements.toFixed(0)} count`);
      console.log(`METRIC ${name}.statements.time ${statementMs.toFixed(1)} ms`);
    }
  });
};
