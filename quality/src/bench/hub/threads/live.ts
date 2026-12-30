// S13: a new entry of an agent thread, from just before the upload of its daemon to the socket of the open thread, and the whole thread
// read again through the same subscription. The thread has 20,000 entries (seed `long-threads`).
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { documentOf } from "../documents/frozen.ts";
import { enrolDevice, type Enrolled } from "../ingest.ts";
import { THREAD_ENTRIES_DOCUMENT } from "../operations.ts";
import { BenchError, benchContext, eachRun, settle, targetOf, waitForHealth, type BenchContext } from "../runs.ts";
import type { HubSession } from "../session.ts";
import { openSubscription, type Subscription } from "../socket.ts";
import { perRequest, readStatements, resetStatements } from "../statements.ts";
import { keyOffer, newDeviceKey, signatureHeader, type DeviceKey } from "./device-key.ts";

const PATH = "/daemon/v1/threads/entries";
const HELD_ENTRIES = 20_000;
/** The hub reads a followed thread again after this time (`agent_threads/graphql.rs`, `next`). */
const POLL_MS = 500;

/** The daemon of the thread `bench-long-working`; `sequence` is the last entry that the hub holds. */
interface Uploader {
  hub: HubSession;
  key: DeviceKey;
  enrolled: Enrolled;
  threadId: string;
  runnerId: string;
  sequence: number;
}
/** The body of an upload of one entry of about 1 KB, with the summary of its thread. */
function uploadBody(uploader: Uploader): string {
  const now = new Date().toISOString();
  return JSON.stringify({
    device: uploader.enrolled.deviceId,
    summary: {
      runnerId: uploader.runnerId, program: "claude_code", state: "working", title: "Long thread: working",
      startedAt: "2026-01-01T00:00:00Z", activityAt: now, revision: uploader.sequence, repository: "github.com/bench/repository-1",
    },
    entries: [{ sequence: uploader.sequence, content: { change: "said", event: { kind: "message", text: "a new line of text ".repeat(50) } } }],
  });
}
async function upload(uploader: Uploader): Promise<{ started: number; ms: number }> {
  uploader.sequence++;
  const { hub, key, enrolled } = uploader;
  const body = uploadBody(uploader);
  const headers = {
    "content-type": "application/json", authorization: `Bearer ${enrolled.token}`,
    "anima-signature": signatureHeader(key, { hub: enrolled.hub, deviceId: enrolled.deviceId, path: PATH, body }),
  };
  const started = performance.now();
  const reply = await fetch(`${hub.origin}${PATH}`, { method: "POST", headers, body });
  const text = await reply.text();
  const ms = performance.now() - started;
  if (!reply.ok) throw new BenchError(`thread upload answered HTTP ${reply.status}: ${text.slice(0, 160)}`);
  const { lastSequence } = JSON.parse(text) as { lastSequence: number };
  if (lastSequence !== uploader.sequence) throw new BenchError(`the hub holds entry ${lastSequence}, not ${uploader.sequence}`);
  return { started, ms };
}
const follow = (uploader: Uploader, after: number): Promise<Subscription> => openSubscription(uploader.hub, {
  query: documentOf(THREAD_ENTRIES_DOCUMENT), variables: { id: uploader.threadId, afterSequence: String(after) },
  wanted: (data) => (data as { agentThreadEntries?: unknown } | undefined)?.agentThreadEntries !== undefined,
});
async function openUploader(hub: HubSession): Promise<Uploader> {
  const [threadId = "", runnerId = ""] = psql(hub.server, hub.database, "SELECT id, runner_id FROM agent_threads.summaries WHERE title = 'Long thread: working';").trim().split("|");
  if (threadId === "") throw new BenchError("no long thread: run with --seed long-threads");
  const key = newDeviceKey();
  const enrolled = await enrolDevice(hub, targetOf(hub, "device-00502").deviceId, (code) => keyOffer(key, code));
  return { hub, key, enrolled, threadId, runnerId, sequence: HELD_ENTRIES };
}
interface Entry {
  eventMs: number;
  postMs: number;
}
/** New entries spread evenly over the time between two reads of the hub, because an agent writes at any moment of it. */
async function liveEntries(uploader: Uploader, count: number): Promise<Entry[]> {
  const socket = await follow(uploader, uploader.sequence);
  try {
    await upload(uploader);
    await socket.nextArrival(5000);
    const entries: Entry[] = [];
    for (let i = 0; i < count; i++) {
      await Bun.sleep(((i + 0.5) / count) * POLL_MS);
      const { started, ms } = await upload(uploader);
      entries.push({ eventMs: (await socket.nextArrival(5000)) - started, postMs: ms });
    }
    return entries;
  } finally {
    socket.close();
  }
}
/** The time from the opening of the socket until each of the held entries has arrived. */
async function catchUp(uploader: Uploader): Promise<number> {
  const started = performance.now();
  const socket = await follow(uploader, 0);
  try {
    return (await socket.arrivalOf(HELD_ENTRIES, 60_000)) - started;
  } finally {
    socket.close();
  }
}
/** Statements for one upload alone, with no thread followed. */
async function uploadStatements(uploader: Uploader, count: number): Promise<number> {
  const { server, database } = uploader.hub;
  resetStatements(server, database);
  for (let i = 0; i < count; i++) await upload(uploader);
  return perRequest(readStatements(server, database), count).statements;
}
function keep(context: BenchContext, run: number, entries: Entry[], more: { catchUpMs: number; statements: number }): void {
  const events = entries.map((entry) => entry.eventMs);
  const posts = summarise(entries.map((entry) => entry.postMs)).median;
  record({
    metric: "s13-thread-live", commit: context.commit, unit: "ms",
    clock: {
      start: `performance.now() just before fetch() of POST ${PATH} (one entry of about 1 KB, signed with the device key)`,
      stop: "the message `next` of `agentThreadEntries` arrives in the onmessage handler of the subscription socket",
      where: "the harness (bun) on loopback; at the socket of the open thread, NOT on a screen",
    },
    samples: events,
    counts: { run, fleet: context.fleet, entries: entries.length, held_entries: HELD_ENTRIES, post_p50_ms: posts, catch_up_ms: more.catchUpMs, statements_per_upload: more.statements },
    notes: [`the uploads are spread evenly over ${POLL_MS} ms after the arrival before`, "catch_up_ms: from the opening of the socket to the last of the held entries"],
  });
  console.log(`METRIC ThreadEntry.p50 ${summarise(events).median.toFixed(3)} ms`);
  console.log(`METRIC ThreadEntry.max ${Math.max(...events).toFixed(3)} ms`);
  console.log(`METRIC ThreadEntry.post.p50 ${posts.toFixed(3)} ms`);
  console.log(`METRIC ThreadEntry.post.statements ${more.statements} count`);
  console.log(`METRIC ThreadCatchUp ${more.catchUpMs.toFixed(3)} ms`);
}
export const threadLive: Command = async (root, args) => {
  const context = benchContext(root, args, 18449);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const uploader = await openUploader(hub);
    const catchUpMs = await catchUp(uploader);
    const entries = await liveEntries(uploader, numberOf(args, "--requests", 20));
    keep(context, run, entries, { catchUpMs, statements: await uploadStatements(uploader, 20) });
  });
};
