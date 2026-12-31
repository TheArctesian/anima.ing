// A stand-in daemon that lets threads start on its computer (K10 Section 6.5): its signed requests, and one thread that the operator
// started on it and that takes prompts. No agent runs.
import { randomUUID } from "node:crypto";
import { pushBody, startCursor, type Enrolled } from "../ingest.ts";
import { BenchError, problemOf } from "../runs.ts";
import { graphql, type HubSession } from "../session.ts";
import { signatureHeader, type DeviceKey } from "./device-key.ts";

const FOLDER = "/var/code/example";
const START = "mutation($input: AgentThreadStartInput!) { startAgentThread(input: $input) { launch state firstCommand } }";

export interface RemoteDaemon {
  hub: HubSession;
  key: DeviceKey;
  enrolled: Enrolled;
}
export interface Reply {
  status: number;
  body: unknown;
  /** `performance.now()` when the whole answer was read. */
  at: number;
}
export async function post({ hub, key, enrolled }: RemoteDaemon, path: string, message: unknown): Promise<Reply> {
  const body = typeof message === "string" ? message : JSON.stringify(message);
  const reply = await fetch(`${hub.origin}${path}`, {
    method: "POST", body,
    headers: {
      "content-type": "application/json", authorization: `Bearer ${enrolled.token}`,
      "anima-signature": signatureHeader(key, { hub: enrolled.hub, deviceId: enrolled.deviceId, path, body }),
    },
  });
  const text = await reply.text();
  return { status: reply.status, body: text === "" ? null : (JSON.parse(text) as unknown), at: performance.now() };
}
async function expected(daemon: RemoteDaemon, [path, status]: [string, number], message: unknown): Promise<unknown> {
  const reply = await post(daemon, path, message);
  if (reply.status !== status) throw new BenchError(`${path} answered HTTP ${reply.status}: ${JSON.stringify(reply.body)}`);
  return reply.body;
}
/** One long poll for commands; the hub answers after 25 s at most, with `null` here when nothing came. */
export async function poll(daemon: RemoteDaemon): Promise<{ id: string; at: number } | null> {
  const { status, body, at } = await post(daemon, "/work/v1/commands", { device: daemon.enrolled.deviceId });
  if (status === 204) return null;
  const [command] = (body as { commands?: { id: string }[] } | null)?.commands ?? [];
  if (status !== 200 || command === undefined) throw new BenchError(`the poll answered HTTP ${status}: ${JSON.stringify(body)}`);
  return { id: command.id, at };
}
export async function recorded(daemon: RemoteDaemon, id: string): Promise<void> {
  await expected(daemon, ["/work/v1/command-result", 200], { id, outcome: "recorded", cause: null });
}
export interface RemoteThread {
  /** The thread as the client names it. */
  id: string;
  launch: string;
  runner: string;
  project: string;
}
const offer = (daemon: RemoteDaemon, project: string): unknown => ({
  device: daemon.enrolled.deviceId, switch: "off", threads: "on", types: ["agent_thread"], kinds: ["person"], os: "linux", architecture: "x86_64",
  free: { slots: 1, memoryBytes: 0, diskBytes: 0 }, threadTargets: [{ project, folder: FOLDER, program: "codex" }],
});
/** What a daemon says again every few seconds: that threads may start here, and that this one takes prompts. The hub believes each for 30 s. */
export async function stayOpen(daemon: RemoteDaemon, thread: RemoteThread): Promise<void> {
  await expected(daemon, ["/work/v1/claim", 204], offer(daemon, thread.project));
  await expected(daemon, ["/work/v1/thread-control", 204], {
    device: daemon.enrolled.deviceId, launch: thread.launch, runner: thread.runner,
    offer: { process: "process-1", revision: 1, actions: ["prompt"], stopTargets: [], requests: [] },
  });
}
async function publishSummary(daemon: RemoteDaemon, runner: string): Promise<string> {
  const now = new Date().toISOString();
  const batch = JSON.parse(pushBody(daemon.enrolled.deviceId, startCursor(Date.now()), 1)) as Record<string, unknown>;
  const summary = { runnerId: runner, program: "codex", state: "idle", title: "Bench thread", startedAt: now, activityAt: now, revision: 1 };
  const body = await expected(daemon, ["/daemon/v1/push", 200], { ...batch, agentThreads: { count: 1, countRevision: 1, summaries: [summary] } });
  const id = (body as { agentThreads?: { summaries: { id: string }[] } }).agentThreads?.summaries[0]?.id;
  if (id === undefined) throw new BenchError("the hub gave the thread no ID");
  return id;
}
/** The operator starts a thread; the daemon takes the launch, says that it began, and takes its first prompt. */
export async function startThread(daemon: RemoteDaemon): Promise<RemoteThread> {
  const device = daemon.enrolled.deviceId;
  const [launch, runner, project] = [randomUUID(), randomUUID(), randomUUID()];
  await expected(daemon, ["/work/v1/claim", 204], offer(daemon, project));
  const input = { launch, device, project, folder: FOLDER, program: "codex", access: "ask", prompt: "The first prompt" };
  const problem = problemOf(await graphql(daemon.hub, START, { input }));
  if (problem !== null) throw new BenchError(`startAgentThread: ${problem}`);
  const work = (await expected(daemon, ["/work/v1/claim", 200], offer(daemon, project))) as { id: string };
  const claimed = { device, launch, work: work.id, attempt: 1 };
  await expected(daemon, ["/work/v1/thread-dispatch", 200], { ...claimed, runner });
  const id = await publishSummary(daemon, runner);
  await expected(daemon, ["/work/v1/thread-launch-evidence", 200], { ...claimed, outcome: "created", thread: runner });
  const thread = { id, launch, runner, project };
  await stayOpen(daemon, thread);
  const first = await poll(daemon);
  if (first === null) throw new BenchError("the first prompt did not come");
  await recorded(daemon, first.id);
  return thread;
}
