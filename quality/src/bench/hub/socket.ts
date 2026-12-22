// S8: from just before a push to the arrival of its event at a `graphql-transport-ws` subscription socket.
// Measured at the socket (the handler of the message in the harness), not on a screen.
import type { Command } from "../command.ts";
import { numberOf } from "../arguments.ts";
import { record } from "../run-record.ts";
import { summarise } from "../samples.ts";
import { documentOf } from "./documents/frozen.ts";
import { openSource, pushPoints, type Source } from "./ingest.ts";
import { SUBSCRIPTION_DOCUMENT } from "./operations.ts";
import { BenchError, benchContext, eachRun, settle, waitForHealth } from "./runs.ts";
import type { HubSession } from "./session.ts";

export interface Subscription {
  /** `performance.now()` of the next matching event, or a `BenchError` after `timeoutMs`. */
  nextArrival(timeoutMs: number): Promise<number>;
  /** Waits for `count` matching events, takes them all and gives the time of the last. */
  arrivalOf(count: number, timeoutMs: number): Promise<number>;
  discardArrivals(): void;
  close(): void;
}
/** What to subscribe to, and which of its events count. */
export interface Watched {
  query: string;
  variables?: Record<string, unknown>;
  wanted(data: unknown): boolean;
}
/** The readings of one device, of all that the subscription of the Devices screen gives. */
export const readingsOf = (deviceId: string) => (data: unknown): boolean =>
  (data as { metricsAdded?: { deviceId?: string } } | undefined)?.metricsAdded?.deviceId === deviceId;
/** The messages of the protocol that matter here (pure): a wanted event, or the fault of the server. */
export function classify(raw: string, wanted: Watched["wanted"]): "ack" | "event" | "other" | { fault: string } {
  const message = JSON.parse(raw) as { type?: string; payload?: unknown };
  if (message.type === "connection_ack") return "ack";
  if (message.type === "error" || message.type === "complete") return { fault: raw.slice(0, 200) };
  if (message.type !== "next") return "other";
  return wanted((message.payload as { data?: unknown }).data) ? "event" : "other";
}
export function openSubscription(hub: HubSession, { query, variables, wanted }: Watched): Promise<Subscription> {
  const socket = new WebSocket(`${hub.origin.replace("http", "ws")}/graphql`, "graphql-transport-ws");
  const arrivals: number[] = [];
  return new Promise((resolve, reject) => {
    socket.onopen = () => socket.send(JSON.stringify({ type: "connection_init", payload: { authorization: `Bearer ${hub.token}` } }));
    socket.onerror = () => reject(new BenchError("the subscription socket failed"));
    socket.onclose = (event) => reject(new BenchError(`the subscription socket closed (${event.code} ${event.reason})`));
    socket.onmessage = (event) => {
      const at = performance.now();
      const kind = classify(String(event.data), wanted);
      if (typeof kind === "object") reject(new BenchError(`the subscription failed: ${kind.fault}`));
      else if (kind === "event") arrivals.push(at);
      else if (kind === "ack") {
        socket.send(JSON.stringify({ id: "1", type: "subscribe", payload: { query, variables } }));
        const arrivalOf = async (count: number, timeoutMs: number): Promise<number> => {
          const waitStart = performance.now();
          while (arrivals.length < count) {
            if (performance.now() - waitStart > timeoutMs) throw new BenchError(`${arrivals.length} of ${count} events at the socket in ${timeoutMs} ms`);
            await Bun.sleep(1);
          }
          return arrivals.splice(0, count).at(-1) ?? Number.NaN;
        };
        resolve({
          arrivalOf,
          nextArrival: (timeoutMs) => arrivalOf(1, timeoutMs),
          discardArrivals: () => void arrivals.splice(0),
          close: () => {
            socket.onclose = null;
            socket.close();
          },
        });
      }
    };
  });
}
/** The socket and the daemon of one run. */
interface Rig {
  subscription: Subscription;
  source: Source;
}
async function oneEvent({ subscription, source }: Rig): Promise<{ eventMs: number; postMs: number }> {
  subscription.discardArrivals();
  const started = performance.now();
  const pushed = await pushPoints(source, 1);
  const arrival = await subscription.nextArrival(5000);
  return { eventMs: arrival - started, postMs: pushed.ms };
}
/** The warm-up pushes also prove that the subscription is registered: an event that does not arrive is only a fault when none does. */
async function warmUp(rig: Rig, warmups: number): Promise<void> {
  let arrived = 0;
  for (let i = 0; i < warmups; i++) {
    try {
      await oneEvent(rig);
      arrived++;
    } catch (error) {
      if (!(error instanceof BenchError)) throw error;
    }
  }
  if (arrived === 0) throw new BenchError("no warm-up push produced an event at the subscription socket");
}
export const ingestToSocket: Command = async (root, args) => {
  const context = benchContext(root, args, 18448);
  const requests = numberOf(args, "--requests", 30);
  const warmups = numberOf(args, "--warmups", 5);
  return eachRun(context, async (hub, run) => {
    await waitForHealth(hub);
    await settle(numberOf(args, "--settle-ms", 2000));
    const source = await openSource(hub);
    const subscription = await openSubscription(hub, { query: documentOf(SUBSCRIPTION_DOCUMENT), wanted: readingsOf(source.enrolled.deviceId) });
    try {
      const rig: Rig = { subscription, source };
      await warmUp(rig, warmups);
      const events: { eventMs: number; postMs: number }[] = [];
      for (let i = 0; i < requests; i++) events.push(await oneEvent(rig));
      const posts = events.map((event) => event.postMs).sort((a, b) => a - b);
      record({
        metric: "s8-ingest-to-socket", commit: context.commit, unit: "ms",
        clock: {
          start: "performance.now() just before fetch() of POST /daemon/v1/push (one point, one series cpu_percent)",
          stop: "the message `next` of `metricsAdded` for that device arrives in the onmessage handler of the subscription socket",
          where: "the harness (bun) on loopback; at the subscription socket of the Devices screen document CardReadingsAdded, NOT on a screen",
        },
        samples: events.map((event) => event.eventMs),
        counts: { run, fleet: context.fleet, events: requests, warmups, post_p50_ms: Math.round((posts[Math.floor(posts.length / 2)] ?? Number.NaN) * 100) / 100 },
        notes: ["post_p50_ms is the time of the push request alone; the event can arrive before or after the answer of the push"],
      });
      console.log(`METRIC PushToEvent.p50 ${summarise(events.map((event) => event.eventMs)).median.toFixed(3)} ms`);
      console.log(`METRIC PushToEvent.post.p50 ${summarise(posts).median.toFixed(3)} ms`);
    } finally {
      subscription.close();
    }
  });
};
