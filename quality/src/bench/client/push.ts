// Changes for the screen: daemon pushes to the hub, signed as an enrolled daemon (the one door that ingestion has, `/daemon/v1/push`).
import { graphql } from "../hub/session.ts";
import { psql } from "../postgres.ts";
import type { Stack } from "./stack.ts";

export interface Pusher {
  devices: string[];
  /** Rounds that can still be pushed before the points reach the present. */
  remaining(): number;
  /** One value for each device in one round, back to back, at most `concurrency` at the same time. Returns the pushes that the hub took. */
  round(value: (device: number) => number): Promise<{ taken: number; refused: number }>;
  /** One push at the present time; the times are `performance.timeOrigin + performance.now()` so that the page's clock compares. */
  one(device: number, value: number): Promise<{ sentAt: number; ackAt: number; ok: boolean }>;
}

/** Pushes at the same time: 16 were answered 503 UNAVAILABLE by the hub (pinned to 4 logical CPUs) for most of a round. */
const CONCURRENCY = 4;
/** The hub takes the points of a device on a grid of 10 s (any other second: 400 MALFORMED, found by trying), none in the future and none older than about an hour (422 OUT_OF_RANGE). */
const POINT_STEP_S = 10;
const POINTS_BEHIND_S = 3000;

/** The same clock as the page: wall time in ms with a fraction. */
export const wallNow = (): number => performance.timeOrigin + performance.now();

const utc = (seconds: number): string => new Date(seconds * 1000).toISOString().replace(/\.\d+Z$/, "Z");

/** Enrolment is slow (a key and a token are made), so it runs few at a time: 16 at a time was answered 503 UNAVAILABLE. */
const ENROL_CONCURRENCY = 4;
const ENROL_ATTEMPTS = 5;

async function tokenOnce(stack: Stack, deviceId: string): Promise<{ token: string } | { status: number; body: string } | null> {
  const made = await graphql(stack.hub, "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code } }", { id: deviceId });
  const code = (made.body as { data?: { enrolDaemon?: { code?: string } } }).data?.enrolDaemon?.code;
  if (code === undefined && JSON.stringify(made.body).includes("NOT_FOUND")) return null;
  if (code === undefined) throw new Error(`bench: enrolDaemon refused for ${deviceId}: ${JSON.stringify(made.body).slice(0, 300)}`);
  const response = await fetch(`${stack.hub.origin}/daemon/v1/enrol`, {
    method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ code }),
  });
  const text = await response.text();
  const token = (JSON.parse(text) as { token?: string }).token;
  return token === undefined ? { status: response.status, body: text.slice(0, 200) } : { token };
}

/** The token of the device, or `null` for a device that the hub does not list for enrolment (the hub answers NOT_FOUND). */
async function tokenOf(stack: Stack, deviceId: string): Promise<string | null> {
  let last = "";
  for (let attempt = 0; attempt < ENROL_ATTEMPTS; attempt++) {
    const one = await tokenOnce(stack, deviceId);
    if (one === null) return null;
    if ("token" in one) return one.token;
    last = `${one.status} ${one.body}`;
    await Bun.sleep(250 * (attempt + 1));
  }
  throw new Error(`bench: /daemon/v1/enrol failed ${ENROL_ATTEMPTS} times for ${deviceId}: ${last}`);
}

/** The first `count` devices by name. */
export function firstDevices(stack: Stack, count: number): string[] {
  return psql(stack.hub.server, stack.hub.database, `SELECT id FROM devices.devices ORDER BY name LIMIT ${count};`).trim().split("\n").filter((line) => line !== "");
}

/** Enrol the devices and keep their tokens; the setup is not timed. */
export async function enrolDevices(stack: Stack, wanted: string[]): Promise<Pusher> {
  const found: (string | null)[] = new Array<string | null>(wanted.length).fill(null);
  for (let start = 0; start < wanted.length; start += ENROL_CONCURRENCY) {
    await Promise.all(wanted.slice(start, start + ENROL_CONCURRENCY).map(async (id, offset) => { found[start + offset] = await tokenOf(stack, id); }));
  }
  const ids = wanted.filter((_, at) => found[at] !== null);
  const tokens = found.filter((token): token is string => token !== null);
  if (ids.length < wanted.length) console.error(`bench: ${wanted.length - ids.length} of ${wanted.length} devices could not be enrolled (NOT_FOUND) and are left out`);
  let lastAt = Math.floor(Date.now() / 1000 / POINT_STEP_S) * POINT_STEP_S - POINTS_BEHIND_S;
  /** The last point of each device that `one` pushed. */
  const presentAt: number[] = [];
  let reported = false;
  const push = async (device: number, value: number, at: number): Promise<{ sentAt: number; ackAt: number; ok: boolean }> => {
    const sentAt = wallNow();
    const response = await fetch(`${stack.hub.origin}/daemon/v1/push`, {
      method: "POST",
      headers: { "content-type": "application/json", authorization: `Bearer ${tokens[device]}` },
      body: JSON.stringify({ device: ids[device], series: [{ kind: "cpu_percent" }], points: [{ at: utc(at), mean: [value] }] }),
    });
    const answer = await response.text();
    const ok = response.status === 200 || response.status === 204;
    if (!ok && !reported) {
      reported = true;
      console.error(`bench: the hub refused a push: ${response.status} ${answer.slice(0, 300)}`);
    }
    return { sentAt, ackAt: wallNow(), ok };
  };
  return {
    devices: ids,
    remaining: () => Math.floor(Date.now() / 1000 / POINT_STEP_S) - lastAt / POINT_STEP_S - 1,
    one: (device, value) => {
      const at = Math.max(Math.floor(Date.now() / 1000 / POINT_STEP_S) * POINT_STEP_S, (presentAt[device] ?? 0) + POINT_STEP_S);
      presentAt[device] = at;
      return push(device, value, at);
    },
    round: async (value) => {
      const at = (lastAt += POINT_STEP_S);
      let taken = 0;
      let refused = 0;
      for (let start = 0; start < ids.length; start += CONCURRENCY) {
        const sent = await Promise.all(Array.from({ length: Math.min(CONCURRENCY, ids.length - start) }, (_, offset) => push(start + offset, value(start + offset), at)));
        for (const one of sent) {
          if (one.ok) taken++;
          else refused++;
        }
      }
      return { taken, refused };
    },
  };
}
