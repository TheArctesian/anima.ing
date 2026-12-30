import type { BrowserContext, Route, WebSocketRoute } from '@playwright/test';
import { COOKIE_MAX_AGE_SECONDS, HUB_HOST, HUB_ORIGIN, SESSION_COOKIE } from './access';
import { noteClosing, untilClosed } from './closed';
import { loadFixtures, type Fixtures } from './fixtures';
import { answerGraphql } from './graphql/graphql-answers';
import { loadSchema } from './graphql/graphql-schema';
import { newLive } from './graphql/live';
import { serveGraphqlSocket } from './graphql/graphql-socket';
import { newHubState } from './model';
import { newRecording, type Recorder } from './recorder';
import { staticSite, type StaticSite } from './static-files';
import { serveGuacamole, serveTerminal } from './tunnels';

/** A hub that lives inside one browser context. Every request of the context ends here, so no network is used. */
export interface SyntheticHub {
  readonly recording: Recorder;
  position(id: string, latitude: number, longitude: number): void;
  signIn(): Promise<void>;
  signOut(): Promise<void>;
  /** Each later `ping` of a remote display is answered after `ms`, as on a slow network. */
  slowPings(ms: number): void;
  /** `operation` is the document's operation name; returns how many subscriptions got the event. */
  endSubscription(operation: string, message?: string): number;
  push(operation: string, data: Record<string, unknown>): number;
}

interface Options {
  readonly monitors?: readonly string[];
  readonly onRemoteKey?: (frame: string) => void;
  readonly now?: () => Date;
  readonly fixtures?: (loaded: Fixtures) => Fixtures;
  /** Simulate a dropped tunnel without changing the app's WebSocket implementation. */
  readonly onTerminalOpen?: (disconnect: () => Promise<void>) => void;
  /** Opt in for keyboard tests only. The hub never records terminal contents. */
  readonly onTerminalInput?: (bytes: Uint8Array) => void;
}

const METHOD_NOT_ALLOWED = 405;

async function serveRoute(
  route: Route,
  site: StaticSite,
  answer: (route: Route) => Promise<void>,
  refuse: (url: string) => void,
): Promise<void> {
  const request = route.request();
  const url = new URL(request.url());
  if (url.origin !== HUB_ORIGIN) {
    refuse(request.url());
    await route.abort('blockedbyclient');
  } else if (request.method() === 'POST' && url.pathname === '/graphql') {
    await answer(route);
  } else if (url.pathname === '/health' && request.method() === 'GET') {
    await route.fulfill({ status: 200, contentType: 'text/plain', body: 'ok' });
  } else if (request.method() !== 'GET' && request.method() !== 'HEAD') {
    await route.fulfill({ status: METHOD_NOT_ALLOWED, headers: { allow: 'GET, HEAD' }, body: '' });
  } else {
    const answered = site.answer(url.pathname);
    await route.fulfill({ status: answered.status, headers: answered.headers, body: answered.body });
  }
}

type SocketServer = (socket: WebSocketRoute) => void | Promise<void>;

async function serveSocket(socket: WebSocketRoute, serve: Record<string, SocketServer>, refuse: (url: string) => void): Promise<void> {
  const url = new URL(socket.url());
  const serveOne = url.origin === `wss://${HUB_HOST}` ? serve[url.pathname] : undefined;
  if (serveOne === undefined) {
    refuse(socket.url());
    await socket.close({ code: 1008, reason: 'Refused' });
  } else {
    await serveOne(socket);
  }
}

/** Installs the hub on `context` at `https://hub.anima.ing`; it aborts and counts every request to another origin. */
export async function installSyntheticHub(context: BrowserContext, options: Options = {}): Promise<SyntheticHub> {
  const now = options.now ?? (() => new Date());
  const state = newHubState((options.fixtures ?? ((loaded) => loaded))(loadFixtures()), now);
  const recording = newRecording();
  const live = newLive();
  let pingDelayMs = 0;
  const schema = loadSchema();
  const site = staticSite();
  const refuse = (url: string): void => recording.refuseForeign(url);
  const graphql = (route: Route): Promise<void> => answerGraphql({ context, schema, state, recording }, route);
  noteClosing(context);
  await context.route('**/*', (route) => untilClosed(() => serveRoute(route, site, graphql, refuse), context));
  const servers: Record<string, SocketServer> = {
    '/graphql': (socket) => serveGraphqlSocket({ context, state, recording, live }, socket),
    '/terminal': (socket) => {
      serveTerminal({ state, recording }, socket, options.onTerminalInput);
      options.onTerminalOpen?.(() => socket.close({ code: 1006, reason: 'Disconnected' }));
    },
    '/tunnel': (socket) => {
      serveGuacamole({ state, recording, pingDelayMs: () => pingDelayMs }, socket, options.monitors, options.onRemoteKey);
    },
  };
  await context.routeWebSocket(/.*/, (socket) => untilClosed(() => serveSocket(socket, servers, refuse), context));
  return {
    recording,
    position(id, latitude, longitude) {
      state.mapReports.set(id, { latitude, longitude, accuracy: 10, observedAt: now().toISOString() });
    },
    async signIn() {
      const expires = Math.floor(now().getTime() / 1000) + COOKIE_MAX_AGE_SECONDS;
      const value = state.browserSessions.issue();
      await context.addCookies([{ name: SESSION_COOKIE, value, url: HUB_ORIGIN, httpOnly: true, secure: true, sameSite: 'Strict', expires }]);
    },
    signOut: () => context.clearCookies({ name: SESSION_COOKIE }),
    slowPings: (ms) => {
      pingDelayMs = ms;
    },
    endSubscription: (operation, message) => live.end(operation, message),
    push: (operation, data) => live.push(operation, data),
  };
}
