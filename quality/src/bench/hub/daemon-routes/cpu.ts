// The processor time of the hub for a run of requests, without what it uses for its background work in as much time.
import { processorMs } from "../../processes.ts";
import type { HubSession } from "../session.ts";

/** Long enough to hold several rounds of the check scheduler, which runs each second. */
const IDLE_MS = 3000;

async function usedDuring(hub: HubSession, work: () => Promise<void>): Promise<{ hubMs: number; wallMs: number }> {
  const before = processorMs([hub.process.pid]);
  const started = performance.now();
  await work();
  return { wallMs: performance.now() - started, hubMs: processorMs([hub.process.pid]) - before };
}
/** The time that `work` costs for each of its `requests`: an estimate, because the background work is not even. Give it a second or more of work. */
export async function processorPerRequest(hub: HubSession, requests: number, work: () => Promise<void>): Promise<number> {
  const idle = await usedDuring(hub, () => Bun.sleep(IDLE_MS));
  const busy = await usedDuring(hub, work);
  return (busy.hubMs - (idle.hubMs * busy.wallMs) / idle.wallMs) / requests;
}
