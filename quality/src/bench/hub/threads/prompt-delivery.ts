// S106: a prompt that the operator sends to an agent on another computer, from the click to the daemon of that computer, which holds its long
// poll `/work/v1/commands` open. The hub looks for commands in steps, so the prompts are spread evenly over one step.
import { randomUUID } from "node:crypto";
import type { Command } from "../../command.ts";
import { numberOf } from "../../arguments.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { enrolDevice } from "../ingest.ts";
import { BenchError, benchContext, eachRun, problemOf, settle, targetOf, waitForHealth } from "../runs.ts";
import { graphql } from "../session.ts";
import { keyOffer, newDeviceKey } from "./device-key.ts";
import { poll, recorded, startThread, stayOpen, type RemoteDaemon, type RemoteThread } from "./remote-daemon.ts";

const PROMPT = "mutation($input: AgentThreadPromptInput!) { sendAgentThreadPrompt(input: $input) { command state cause } }";
/** The sleep between two looks of the hub (`poll_until` in `metrics/ingest/work/remote_threads.rs`). */
const STEP_MS = 250;
/** Whole steps before each prompt: the hub takes 40 prompts at once and then one each second. */
const LEAD_MS = 2 * STEP_MS;
const AGAIN_MS = 8000;

interface Sent {
  /** Until the daemon has the prompt. */
  daemonMs: number;
  /** Until the client has the receipt of the hub. */
  receiptMs: number;
}
async function onePrompt(daemon: RemoteDaemon, thread: RemoteThread, offsetMs: number): Promise<Sent> {
  const waiting = poll(daemon);
  await Bun.sleep(LEAD_MS + offsetMs);
  const command = randomUUID();
  const started = performance.now();
  const answer = await graphql(daemon.hub, PROMPT, { input: { command, thread: thread.id, prompt: "Please also run the tests of this folder. ".repeat(10) } });
  const problem = problemOf(answer);
  if (problem !== null) throw new BenchError(`sendAgentThreadPrompt: ${problem}`);
  const got = await waiting;
  if (got?.id !== command) throw new BenchError(`the daemon got ${got?.id ?? "nothing"}, not the prompt ${command}`);
  await recorded(daemon, command);
  return { daemonMs: got.at - started, receiptMs: answer.ms };
}
export const promptDelivery: Command = async (root, args) => {
  const context = benchContext(root, args, 18465);
  const prompts = numberOf(args, "--requests", 50);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const key = newDeviceKey();
    const enrolled = await enrolDevice(hub, targetOf(hub, "device-00502").deviceId, (code) => keyOffer(key, code));
    const daemon = { hub, key, enrolled };
    const thread = await startThread(daemon);
    let said = performance.now();
    await onePrompt(daemon, thread, 0);
    const sent: Sent[] = [];
    for (let i = 0; i < prompts; i++) {
      if (performance.now() - said > AGAIN_MS) {
        await stayOpen(daemon, thread);
        said = performance.now();
      }
      // Every offset once, in an order that does not grow.
      sent.push(await onePrompt(daemon, thread, ((((i * 7) % prompts) + 0.5) / prompts) * STEP_MS));
    }
    const samples = sent.map((one) => one.daemonMs);
    const [time, receipt] = [summarise(samples), summarise(sent.map((one) => one.receiptMs))];
    record({
      metric: "s106-agent-prompt", commit: context.commit, unit: "ms",
      clock: {
        start: "performance.now() just before fetch() of POST /graphql with sendAgentThreadPrompt",
        stop: "the daemon has read the whole answer of its long poll /work/v1/commands, which holds the prompt",
        where: "client and daemon are both the harness (bun) on loopback; no agent runs",
      },
      samples,
      counts: { run, fleet: context.fleet, prompts, receipt_p50_ms: receipt.median, receipt_p95_ms: receipt.p95 },
      notes: [`the prompts are spread evenly over the ${STEP_MS} ms between two looks of the hub, after ${LEAD_MS} ms of an open poll`],
    });
    console.log(`METRIC AgentPrompt.p50 ${time.median.toFixed(3)} ms`);
    console.log(`METRIC AgentPrompt.p95 ${time.p95.toFixed(3)} ms`);
    console.log(`METRIC AgentPrompt.min ${time.min.toFixed(3)} ms`);
    console.log(`METRIC AgentPrompt.receipt.p50 ${receipt.median.toFixed(3)} ms`);
  });
};
