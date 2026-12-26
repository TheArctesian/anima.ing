// Which way a session goes: straight to the device, which is the default, or through the hub (DRS-008, DRS-011).
import type { AskDirect, SessionHubReason } from './api';

/** After this time the session goes through the hub, with the same ticket (K4 Section 15.1). */
export const DIRECT_LIMIT_MS = 5000;
/** For this time the client does not wait again for a device to which it found no direct path. */
export const NO_PATH_MS = 5 * 60_000;

/** `NO_LINK`: this app has no link, as a browser or a phone. `NO_PATH`: no direct path in time. */
export type HubReason = SessionHubReason | 'NO_LINK' | 'NO_PATH';

export type SessionWay = { readonly kind: 'direct' } | { readonly kind: 'hub'; readonly reason: HubReason };

/** The way and the origin of its tunnel; the ticket is good for each of the two. */
export interface Route {
  readonly origin: string;
  readonly way: SessionWay;
}

export type FindRoute = (deviceId: string, sessionId: string) => Promise<Route>;

/** Where a session starts: the hub at `origin`, and how to find a straight way to a device. */
export interface SessionHub {
  readonly origin: string;
  readonly findRoute?: FindRoute | undefined;
}

/** The link program of this computer. */
export interface ViewerLink {
  key(): Promise<string | undefined>;
  open(viewerKey: string, address: string, withinMs: number): Promise<number | undefined>;
}

export interface Ways {
  readonly hubOrigin: string;
  readonly ask: AskDirect;
  readonly link: ViewerLink;
  readonly now?: () => number;
}

async function within<T>(ms: number, answer: Promise<T>): Promise<T | undefined> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<undefined>((resolve) => {
    timer = setTimeout(resolve, ms, undefined);
  });
  try {
    return await Promise.race([answer, late]);
  } finally {
    clearTimeout(timer);
  }
}

export function findRoutes({ hubOrigin, ask, link, now = Date.now }: Ways): FindRoute {
  const noPathUntil = new Map<string, number>();
  const throughHub = (reason: HubReason): Route => ({ origin: hubOrigin, way: { kind: 'hub', reason } });

  return async (deviceId, sessionId) => {
    if (now() < (noPathUntil.get(deviceId) ?? 0)) return throughHub('NO_PATH');
    const key = await link.key();
    if (key === undefined) return throughHub('NO_LINK');
    const due = now() + DIRECT_LIMIT_MS;
    const answer = await within(DIRECT_LIMIT_MS, ask(sessionId, key));
    if (answer === undefined) return throughHub('NOT_ANSWERED');
    if (!answer.ok) return throughHub('NOT_SUPPORTED');
    const { address, hubReason } = answer.value;
    if (address === null) return throughHub(hubReason ?? 'NOT_SUPPORTED');
    const left = Math.max(0, due - now());
    const port = await within(left, link.open(key, address, left));
    if (port === undefined) {
      noPathUntil.set(deviceId, now() + NO_PATH_MS);
      return throughHub('NO_PATH');
    }
    noPathUntil.delete(deviceId);
    return { origin: `http://127.0.0.1:${String(port)}`, way: { kind: 'direct' } };
  };
}
