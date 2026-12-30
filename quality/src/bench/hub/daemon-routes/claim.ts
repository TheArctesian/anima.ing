// G8: a daemon asks for work, with nothing for it: the claim of `crates/daemon/src/runtime/jobs.rs`, signed with its device key. Once with
// an empty queue, and once with 1,000 jobs that wait for a different machine.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { enrolDevice, type Enrolled } from "../ingest.ts";
import { BenchError, benchContext, eachRun, settle, targetOf, waitForHealth } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";
import { keyOffer, newDeviceKey, signatureHeader, type DeviceKey } from "../threads/device-key.ts";
import { processorPerRequest } from "./cpu.ts";

const PATH = "/work/v1/claim";
const WAITING = 1000;
/** A short window of its own for the statements, so that few of the background work fall in it. */
const COUNTED = 20;

export interface Daemon {
  hub: HubSession;
  key: DeviceKey;
  enrolled: Enrolled;
}
const claimBody = (deviceId: string): string => JSON.stringify({
  buildRecipes: [], device: deviceId, switch: "on", types: ["runner"], kinds: ["container"], os: "linux", architecture: "x86_64",
  free: { slots: 1, memoryBytes: 8_589_934_592, diskBytes: 107_374_182_400 }, holds: [], unclean: false,
});
/** Jobs of the runner for a different architecture, which each claim of this machine looks at and leaves. */
function fillQueue(hub: HubSession): void {
  psql(hub.server, hub.database, `INSERT INTO jobs.jobs (id, work_type, kind, os, architecture, forge, owner, name, parameters, limit_seconds, limit_idle_seconds,
      limit_memory_bytes, limit_disk_bytes, limit_orphan_seconds, state, attempt, created_at, state_changed_at)
    SELECT md5('bench-waiting-' || i)::uuid, 'runner', 'container', 'linux', 'aarch64', 'github', 'bench', 'repository-' || i % 40, '{}'::jsonb,
           3600, 600, 4294967296, 21474836480, 300, 'queued', 0, now() - i * interval '1 second', now() - i * interval '1 second'
    FROM generate_series(1, ${WAITING}) i;
    ANALYZE jobs.jobs;`);
}
/** One signed claim with no work for this machine; the hub then knows it as one that takes work. */
export async function claim({ hub, key, enrolled }: Daemon): Promise<number> {
  const body = claimBody(enrolled.deviceId);
  const headers = {
    "content-type": "application/json", authorization: `Bearer ${enrolled.token}`,
    "anima-signature": signatureHeader(key, { hub: enrolled.hub, deviceId: enrolled.deviceId, path: PATH, body }),
  };
  const started = performance.now();
  const reply = await fetch(`${hub.origin}${PATH}`, { method: "POST", headers, body });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (reply.status !== 204) throw new BenchError(`the claim answered HTTP ${reply.status}: ${text.slice(0, 160)}`);
  return ms;
}
/** How many jobs the hub decided about for this machine: proof that a claim went as far as the queue. */
const decided = ({ hub, enrolled }: Daemon): number =>
  Number(psql(hub.server, hub.database, `SELECT count(*) FROM jobs.decisions WHERE device_id = '${enrolled.deviceId}';`).trim());

export const workClaims: Command = async (root, args) => {
  const context = benchContext(root, args, 18454);
  const requests = numberOf(args, "--requests", 1000);
  const warmups = numberOf(args, "--warmups", 10);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const key = newDeviceKey();
    const enrolled = await enrolDevice(hub, targetOf(hub, "device-00502").deviceId, (code) => keyOffer(key, code));
    const daemon = { hub, key, enrolled };
    for (const { name, waiting } of [{ name: "Claim", waiting: 0 }, { name: "Claim.queue", waiting: WAITING }]) {
      if (waiting > 0) fillQueue(hub);
      for (let i = 0; i < warmups; i++) await claim(daemon);
      const looked = decided(daemon);
      if ((looked > 0) !== (waiting > 0)) throw new BenchError(`the hub decided about ${looked} jobs with ${waiting} in the queue`);
      const samples: number[] = [];
      const processor = await processorPerRequest(hub, requests, async () => {
        for (let i = 0; i < requests; i++) samples.push(await claim(daemon));
      });
      resetStatements(hub.server, hub.database);
      for (let i = 0; i < COUNTED; i++) await claim(daemon);
      const per = perRequest(readStatements(hub.server, hub.database), COUNTED);
      const time = summarise(samples);
      record({
        metric: `g8-work-claim.${name}`, commit: context.commit, unit: "ms",
        clock: {
          start: `performance.now() just before fetch() of POST ${PATH}, signed with the device key`,
          stop: "the whole response (204) is read, in the harness (bun) on loopback",
          where: "client side, loopback; one machine asks, one claim after the other",
        },
        samples,
        counts: {
          run, fleet: context.fleet, requests, warmups, jobs_waiting: waiting, jobs_looked_at: looked, statements_per_claim: per.statements, rows_per_claim: per.rows,
          statement_ms_per_claim: per.ms, cpu_hub_ms: processor, top_statements: per.top.join(" || "),
        },
        notes: ["the processor time is without that of the hub at rest in as much time, measured just before"],
      });
      console.log(`METRIC ${name}.p50 ${time.median.toFixed(3)} ms`);
      console.log(`METRIC ${name}.p95 ${time.p95.toFixed(3)} ms`);
      console.log(`METRIC ${name}.statements ${per.statements} count`);
      console.log(`METRIC ${name}.statements.time ${per.ms.toFixed(3)} ms`);
      console.log(`METRIC ${name}.cpu.hub ${processor.toFixed(3)} ms`);
    }
  });
};
