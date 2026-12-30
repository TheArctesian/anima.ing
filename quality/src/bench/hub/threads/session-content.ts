// S14: the content of a past session, which only its computer holds. The harness is the client and the computer; the time of the
// computer is left out: only the way from the question to the computer and from its answer to the client counts.
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { psql } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { documentOf } from "../documents/frozen.ts";
import { enrolDevice, type Enrolled } from "../ingest.ts";
import { SESSION_CONTENT_DOCUMENT } from "../operations.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, targetOf, waitForHealth } from "../runs.ts";
import { graphql, type HubSession } from "../session.ts";

/** An answer holds at most 64 entries of at most 32 KiB (`daemon-core/src/wire/thread_summaries/sessions.rs`). */
const ENTRIES = 64;
const SIZES = [{ name: "SessionContent", textBytes: 1000 }, { name: "SessionContent.largest", textBytes: 32_000 }];
/** Time for the poll of the computer to reach the hub before the client asks. */
const POLL_LEAD_MS = 20;

interface Computer {
  hub: HubSession;
  enrolled: Enrolled;
  referenceId: string;
}
interface Read {
  /** From the question of the client to the computer. */
  askMs: number;
  /** From the answer of the computer to the last byte at the client. */
  answerMs: number;
  bytes: number;
}
const post = ({ hub, enrolled }: Computer, path: string, body: string): Promise<Response> => fetch(`${hub.origin}${path}`, {
  method: "POST", headers: { "content-type": "application/json", authorization: `Bearer ${enrolled.token}` }, body,
});
/** The entries of an answer, as JSON, made once so that no run times their making. */
function entriesJson(textBytes: number): string {
  const text = "word ".repeat(textBytes / 5);
  return JSON.stringify(Array.from({ length: ENTRIES }, (_, i) => ({ sequence: i + 1, content: { change: "said", event: { kind: "message", text } } })));
}
async function oneRead(computer: Computer, entries: string): Promise<Read> {
  const device = computer.enrolled.deviceId;
  const offered = post(computer, "/daemon/v1/sessions/reads", JSON.stringify({ device })).then(async (reply) => {
    if (reply.status !== 200) throw new BenchError(`the poll for reads answered HTTP ${reply.status}`);
    const { reads } = (await reply.json()) as { reads: { read: string }[] };
    return { at: performance.now(), read: reads[0]?.read ?? "" };
  });
  await Bun.sleep(POLL_LEAD_MS);
  const asked = performance.now();
  const answer = graphql(computer.hub, documentOf(SESSION_CONTENT_DOCUMENT), { id: computer.referenceId });
  const { at, read } = await offered;
  const body = `{"device":"${device}","read":"${read}","state":"read","more":true,"entries":${entries}}`;
  const given = performance.now();
  const taken = post(computer, "/daemon/v1/sessions/content", body);
  const { ms, ...whole } = await answer;
  const problem = problemOf({ ms, ...whole });
  if (problem !== null) throw new BenchError(`${SESSION_CONTENT_DOCUMENT}: ${problem}`);
  const content = (whole.body as { data: { agentSessionContent: { state: string; entries: unknown[] } | null } }).data.agentSessionContent;
  if (content?.state !== "READ" || content.entries.length !== ENTRIES) throw new BenchError(`the content is ${content?.state ?? "missing"} with ${content?.entries.length ?? 0} entries`);
  if ((await taken).status !== 204) throw new BenchError(`the content was answered with HTTP ${(await taken).status}`);
  return { askMs: at - asked, answerMs: ms - (given - asked), bytes: whole.bytes };
}
export const sessionContent: Command = async (root, args) => {
  const context = benchContext(root, args, 18450);
  const requests = numberOf(args, "--requests", 50);
  const warmups = numberOf(args, "--warmups", 5);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const referenceId = psql(hub.server, hub.database, "SELECT id FROM agent_threads.session_references WHERE session_id = 'bench-session';").trim();
    if (referenceId === "") throw new BenchError("no session: run with --seed long-threads");
    const computer = { hub, enrolled: await enrolDevice(hub, targetOf(hub, "device-00502").deviceId), referenceId };
    for (const { name, textBytes } of SIZES) {
      const entries = entriesJson(textBytes);
      for (let i = 0; i < warmups; i++) await oneRead(computer, entries);
      const reads: Read[] = [];
      for (let i = 0; i < requests; i++) reads.push(await oneRead(computer, entries));
      const samples = reads.map((read) => read.askMs + read.answerMs);
      const ask = summarise(reads.map((read) => read.askMs)).median;
      record({
        metric: `s14-session-content.${name}`, commit: context.commit, unit: "ms",
        clock: {
          start: "performance.now() just before fetch() of POST /graphql with the frozen document CodeSessionContent",
          stop: "the whole response body is read; the time between the offer at the computer and its answer is taken out",
          where: "client and computer are both the harness (bun) on loopback; the poll of the computer is open before each question",
        },
        samples,
        counts: { run, fleet: context.fleet, requests, warmups, entries: ENTRIES, text_bytes: textBytes, answer_bytes: reads[0]?.bytes ?? 0, ask_p50_ms: ask },
      });
      console.log(`METRIC ${name}.p50 ${summarise(samples).median.toFixed(3)} ms`);
      console.log(`METRIC ${name}.ask.p50 ${ask.toFixed(3)} ms`);
      console.log(`METRIC ${name}.bytes ${reads[0]?.bytes ?? 0} B`);
    }
  });
};
