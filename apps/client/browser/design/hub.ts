import { graphql, parse } from 'graphql';
import { extensionRows } from '../synthetic/graphql/extensions';
import { fieldFromFixtures, loadSchema } from '../synthetic/graphql/graphql-schema';
import { rootValue, type CallContext } from '../synthetic/graphql/resolvers';
import { HUB_ORIGIN } from '../synthetic/access';
import { loadFixtures, type Row } from '../synthetic/fixtures';
import { allDevices, connection, deviceOf, newHubState } from '../synthetic/model';
import { batches, beatsOf, eventsNow, mapRows, THIS_HOST, withFleet } from './fleet';
import { HUB_PORT, LINK_KEY, LOOPBACK } from './ports';

// The synthetic hub of the browser tests on a real port of this computer, always signed in. It reaches no real hub.

interface Socket {
  readonly data: Set<ReturnType<typeof setInterval>>;
  send(text: string): void;
}

interface HubServer {
  upgrade(request: Request, options: { data: Socket['data']; headers: Record<string, string> }): boolean;
}

declare const Bun: {
  serve(options: {
    hostname: string;
    port: number;
    fetch(request: Request, server: HubServer): Response | undefined | Promise<Response>;
    websocket: { message(socket: Socket, text: string): void; close(socket: Socket): void };
  }): unknown;
};

interface Asked {
  readonly query: string;
  readonly variables?: Record<string, unknown> | null;
  readonly operationName?: string | null;
}

interface DeviceQuery {
  readonly filter?: { status?: string[] | null; tags?: string[] | null; name?: string | null; siteId?: string | null } | null;
  readonly sort?: string | null;
  readonly first?: number | null;
}

const BATCH_MS = 5000;
const WORST_FIRST = ['DOWN', 'DEGRADED', 'UNKNOWN', 'MAINTENANCE', 'UP'];
const schema = loadSchema();
const state = newHubState(withFleet(loadFixtures()), () => new Date());
for (const [id, place] of mapRows()) state.placements.set(id, place);

/** The synthetic device, with a full bar of beats that ends now. */
function withBeats(device: Row): Row {
  const checks = (device.checks as () => Row[])();
  return { ...device, checks: checks.map((check) => ({ ...check, heartbeats: (page: { first?: number | null }) => connection(beatsOf(check, state.now()), page) })) };
}

function devices({ filter, sort, ...page }: DeviceQuery): Row {
  const matching = allDevices(state).filter((device) =>
    (!filter?.status?.length || filter.status.includes(String(device.status))) &&
    (!filter?.tags?.length || filter.tags.some((tag) => (device.tags as string[]).includes(tag))) &&
    (filter?.siteId == null || device.siteId === filter.siteId) &&
    String(device.name).toLowerCase().includes((filter?.name ?? '').toLowerCase()));
  const byName = (one: Row, other: Row): number => (String(one.name) < String(other.name) ? -1 : 1);
  const orders: Record<string, (one: Row, other: Row) => number> = {
    STATUS: (one, other) => WORST_FIRST.indexOf(String(one.status)) - WORST_FIRST.indexOf(String(other.status)),
    UPTIME: (one, other) => (one.uptime as () => number)() - (other.uptime as () => number)(),
  };
  matching.sort((one, other) => (orders[sort ?? '']?.(one, other) ?? 0) || byName(one, other));
  return connection(matching.map(withBeats), page);
}

/** On in the bar, and not in the list of the browser tests. */
const LIBRARY = { key: 'library', name: 'Library', built: true, fixed: false, dataClass: 'A', on: true, needs: [], worksWith: [], neededBy: [], navigation: null, changedAt: null };

const answers = {
  ...rootValue(state),
  extensions: () => [...extensionRows(state.fixtures.extensionsOn), LIBRARY],
  devices,
  device: ({ id }: { id: string }) => {
    const found = deviceOf(state, id);
    return found === null ? null : withBeats(found);
  },
  events: ({ filter, ...page }: { filter?: { deviceId?: string | null; severity?: string[] | null } | null; first?: number | null }) =>
    connection(eventsNow(state.now()).filter((event) =>
      (filter?.deviceId == null || event.deviceId === filter.deviceId) && (!filter?.severity?.length || filter.severity.includes(String(event.severity)))), page),
  linkDevices: () => [{ key: LINK_KEY, fingerprint: 'design', name: 'This Mac', address: THIS_HOST, path: 'DIRECT', streams: 0 }],
};

async function answer(request: Request): Promise<Response> {
  const asked = (await request.json()) as Asked;
  const contextValue: CallContext = { state, caller: 'bearer', origin: HUB_ORIGIN, cookie: null, reply: {} };
  const result = await graphql({
    schema, source: asked.query, rootValue: answers, contextValue, variableValues: asked.variables, operationName: asked.operationName, fieldResolver: fieldFromFixtures,
  });
  for (const problem of result.errors ?? []) console.warn(`${asked.operationName ?? 'query'}: ${problem.message}`);
  return Response.json(result);
}

function subscribe(socket: Socket, id: string, { query, variables }: Asked): void {
  const root = parse(query).definitions.flatMap((found) => (found.kind === 'OperationDefinition' ? found.selectionSet.selections : []))[0];
  if (root?.kind !== 'Field' || root.name.value !== 'metricsAdded') return;
  const only = variables?.deviceId;
  const send = (): void => {
    for (const metricsAdded of batches(() => Math.random() * 2 - 1)) {
      if (only == null || metricsAdded.deviceId === only) socket.send(JSON.stringify({ type: 'next', id, payload: { data: { metricsAdded } } }));
    }
  };
  send();
  socket.data.add(setInterval(send, BATCH_MS));
}

function closed(socket: Socket): void {
  for (const timer of socket.data) clearInterval(timer);
}

Bun.serve({
  hostname: LOOPBACK,
  port: HUB_PORT,
  fetch(request, server) {
    const { pathname } = new URL(request.url);
    if (pathname === '/health') return new Response('ok');
    if (pathname !== '/graphql') return new Response('', { status: 404 });
    if (request.method === 'POST') return answer(request);
    const headers = { 'sec-websocket-protocol': 'graphql-transport-ws' };
    return server.upgrade(request, { data: new Set(), headers }) ? undefined : new Response('', { status: 400 });
  },
  websocket: {
    message(socket, text) {
      const message = JSON.parse(text) as { type: string; id?: string; payload?: Asked };
      if (message.type === 'connection_init') socket.send(JSON.stringify({ type: 'connection_ack' }));
      else if (message.type === 'ping') socket.send(JSON.stringify({ type: 'pong' }));
      else if (message.type === 'subscribe' && message.id !== undefined && message.payload !== undefined) subscribe(socket, message.id, message.payload);
    },
    close: closed,
  },
});
