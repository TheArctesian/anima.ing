import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { parse } from 'graphql';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createHub, createRequestHub, NO_HUB_ADDRESS, TOKEN_UNREADABLE, type Hub, type TokenProvider } from './hub';
import { sendRequest } from './request';
import { acknowledge, FAKE_WEBSOCKET, FakeSocket } from './socket/fake';

const ME = parse('query Me($first: Int) { me { username } }') as TypedDocumentNode<
  { me: { username: string } },
  { first?: number }
>;
const RENAME = parse('mutation Rename { rename }') as TypedDocumentNode<{ rename: boolean }, Record<string, never>>;
const CONTACT_AT = new Date('2026-11-04T10:00:00Z');
const DEFAULT_TIMEOUT_MS = 10_000;

interface Sent {
  readonly url: string;
  readonly headers: Record<string, string>;
  readonly body: unknown;
}

function hubAnswering(answer: (signal?: AbortSignal | null) => Promise<Response>, token: TokenProvider = () => Promise.resolve('s3cret-token')) {
  const sent: Sent[] = [];
  const fakeFetch: typeof fetch = (input, init) => {
    const headers = init?.headers;
    const body = init?.body;
    sent.push({
      url: String(input),
      headers: headers !== undefined && !Array.isArray(headers) && !(headers instanceof Headers) ? headers : {},
      body: typeof body === 'string' ? JSON.parse(body) : undefined,
    });
    return answer(init?.signal);
  };
  const hub: Hub = createHub({ address: NO_HUB_ADDRESS, token, fetch: fakeFetch, WebSocket: FAKE_WEBSOCKET, now: () => CONTACT_AT });
  hubs.push(hub);
  return { hub, sent };
}

const hubs: Hub[] = [];

beforeEach(() => {
  FakeSocket.opened = [];
});

afterEach(async () => {
  await Promise.all(hubs.splice(0).map((hub) => hub.close()));
});

function stalled(signal?: AbortSignal | null): Promise<Response> {
  return new Promise((_resolve, reject) => {
    signal?.addEventListener('abort', () => reject(new DOMException('The operation was aborted.', 'AbortError')));
  });
}

function graphQLAnswer(body: unknown, status = 200): () => Promise<Response> {
  return () => Promise.resolve(new Response(JSON.stringify(body), { status }));
}

/** The connection is lost on the first request; each later one gets `body`. */
function lostOnce(body: unknown): () => Promise<Response> {
  let lost = false;
  return () => {
    if (lost) return graphQLAnswer(body)();
    lost = true;
    return Promise.reject(new TypeError('Load failed'));
  };
}

describe('Hub.request', () => {
  it('HMD-059: an answer of the gateway with no session is UNAUTHENTICATED, so each page sends the browser to the sign-in', async () => {
    const gateway = { error: { code: 'sign_in_needed', message: 'words of the gateway' } };
    const { hub } = hubAnswering(graphQLAnswer(gateway, 401));
    const result = await hub.request(ME, {});
    expect(result).toEqual({ ok: false, error: { code: 'UNAUTHENTICATED', message: 'This browser is signed out. Sign in again.' } });
    expect(hub.status.current).toEqual({ connection: 'connected', lastContactAt: CONTACT_AT });
  });

  it('HMD-063: a hub that starts behind the gateway is UNAVAILABLE with plain words, never an answer that cannot be read', async () => {
    const answers = [
      { code: 'hub_not_ready', status: 503, message: 'Your hub is starting. Try again in a few seconds.', connection: 'unreachable' },
      { code: 'hub_failed', status: 502, message: 'Your hub did not answer. Try again.', connection: 'unreachable' },
      { code: 'too_many_requests', status: 429, message: 'Too many requests. Wait a minute.', connection: 'connected' },
    ];
    for (const { code, status, message, connection } of answers) {
      const { hub } = hubAnswering(graphQLAnswer({ error: { code, message: 'x' } }, status));
      expect(await hub.request(ME, {}), code).toEqual({ ok: false, error: { code: 'UNAVAILABLE', message } });
      expect(hub.status.current.connection, code).toBe(connection);
    }
  });

  it('CQ-045: posts the document and variables to /graphql with the bearer token', async () => {
    const { hub, sent } = hubAnswering(graphQLAnswer({ data: { me: { username: 'op' } } }));
    const result = await hub.request(ME, { first: 3 });
    expect(result).toEqual({ ok: true, value: { me: { username: 'op' } } });
    expect(sent).toHaveLength(1);
    expect(sent[0]?.url).toBe(NO_HUB_ADDRESS.http);
    expect(sent[0]?.headers.authorization).toBe('Bearer s3cret-token');
    expect(sent[0]?.body).toEqual({ query: expect.stringContaining('me {') as unknown, variables: { first: 3 } });
  });

  it('API-003: sends no authorization header before login', async () => {
    const { hub, sent } = hubAnswering(graphQLAnswer({ data: { me: { username: 'op' } } }), () => Promise.resolve(null));
    await hub.request(ME, {});
    expect(sent[0]?.headers).not.toHaveProperty('authorization');
  });

  it('NET-004: a refused token still counts as contact', async () => {
    const refused = { errors: [{ message: 'Log in again.', extensions: { code: 'UNAUTHENTICATED' } }] };
    const { hub } = hubAnswering(graphQLAnswer(refused, 401));
    const result = await hub.request(ME, {});
    expect(result).toEqual({ ok: false, error: { code: 'UNAUTHENTICATED', message: 'Log in again.' } });
    expect(hub.status.current).toEqual({ connection: 'connected', lastContactAt: CONTACT_AT });
  });

  it('an answer that is not GraphQL is malformed and is not contact', async () => {
    const { hub } = hubAnswering(() => Promise.resolve(new Response('<html>Bad Gateway</html>', { status: 502 })));
    const result = await hub.request(ME, {});
    expect(result.ok ? undefined : result.error.code).toBe('malformed');
    expect(hub.status.current.lastContactAt).toBeNull();
  });

  it('LOG-007: no error result holds the token', async () => {
    const answers = [
      () => Promise.reject(new TypeError('Failed to fetch')),
      () => Promise.resolve(new Response('garbled{')),
      graphQLAnswer({ errors: [{ message: 'No.', extensions: { code: 'FORBIDDEN' } }] }),
    ];
    for (const answer of answers) {
      const { hub } = hubAnswering(answer);
      expect(JSON.stringify(await hub.request(ME, {}))).not.toContain('s3cret-token');
    }
  });
});

describe('Hub.request on a lost connection', () => {
  it('NET-004: a network failure is unreachable and the status follows', async () => {
    const { hub, sent } = hubAnswering(() => Promise.reject(new TypeError('Failed to fetch')));
    const result = await hub.request(ME, {});
    expect(result.ok ? undefined : result.error.code).toBe('unreachable');
    expect(hub.status.current).toEqual({ connection: 'unreachable', lastContactAt: null });
    expect(sent).toHaveLength(2);
  });

  it('NET-004: a query whose connection was lost goes once more, and its answer is contact', async () => {
    const { hub, sent } = hubAnswering(lostOnce({ data: { me: { username: 'op' } } }));
    const result = await hub.request(ME, {});
    expect(result).toEqual({ ok: true, value: { me: { username: 'op' } } });
    expect(sent).toHaveLength(2);
    expect(hub.status.current).toEqual({ connection: 'connected', lastContactAt: CONTACT_AT });
  });

  it('NET-004: a mutation whose connection was lost goes only once, because the hub may have run it', async () => {
    const { hub, sent } = hubAnswering(lostOnce({ data: { rename: true } }));
    const result = await hub.request(RENAME, {});
    expect(result.ok ? undefined : result.error.code).toBe('unreachable');
    expect(sent).toHaveLength(1);
  });
});

describe('Hub.request on a stalled link', () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  it('NET-004: no answer within the timeout is unreachable and the status follows', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
    const { hub, sent } = hubAnswering(stalled);
    const [socket] = FakeSocket.opened;
    if (socket === undefined) throw new Error('no socket was opened');
    await acknowledge(socket);
    expect(hub.status.current.connection).toBe('connected');
    let settled = false;
    const pending = hub.request(ME, {}).then((result) => {
      settled = true;
      return result;
    });
    await vi.advanceTimersByTimeAsync(DEFAULT_TIMEOUT_MS - 1);
    expect(settled).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    const result = await pending;
    expect(result.ok ? undefined : result.error.code).toBe('unreachable');
    expect(hub.status.current.connection).toBe('unreachable');
    expect(sent).toHaveLength(1);
  });
});

describe('Hub.request with an unreadable token', () => {
  it('LOG-007: a rejecting token provider gives UNAUTHENTICATED without its reason and sends nothing', async () => {
    const { hub, sent } = hubAnswering(graphQLAnswer({ data: {} }), () => Promise.reject(new Error('keychain item s3cret-token locked')));
    const result = await hub.request(ME, {});
    expect(result).toEqual({ ok: false, error: { code: 'UNAUTHENTICATED', message: 'The access token could not be read.' } });
    expect(result.ok ? undefined : result.error).toBe(TOKEN_UNREADABLE);
    expect(JSON.stringify(result)).not.toContain('s3cret-token');
    expect(sent).toEqual([]);
    expect(hub.status.current.connection).toBe('connecting');
  });
});

describe('createRequestHub', () => {
  it('BLD-022, D-1: sends requests with its own token and opens no socket', async () => {
    const sent: Sent[] = [];
    const fakeFetch: typeof fetch = (input, init) => {
      const headers = init?.headers;
      sent.push({ url: String(input), headers: headers !== undefined && !Array.isArray(headers) && !(headers instanceof Headers) ? headers : {}, body: undefined });
      return Promise.resolve(new Response(JSON.stringify({ data: { me: { username: 'builder' } } })));
    };
    const hub = createRequestHub({ address: NO_HUB_ADDRESS, token: () => Promise.resolve('builder-token'), fetch: fakeFetch });
    await expect(hub.request(ME, {})).resolves.toEqual({ ok: true, value: { me: { username: 'builder' } } });
    expect(sent).toHaveLength(1);
    expect(sent[0]?.headers.authorization).toBe('Bearer builder-token');
    expect(FakeSocket.opened).toHaveLength(0);
  });
});

it('H128: only returned answer text has a length, including the negotiated bearer reply', async () => {
  const query = parse('query HostingApplicationWork { applicationWork(applicationId: "app", includeBack: true) { nodes { id } } }');
  const message = 'Unknown argument "includeBack" on field "applicationWork" of type "Query".';
  const unsupported = JSON.stringify({ errors: [{ message }] });
  const reply = JSON.stringify({ data: { applicationWork: { nodes: [] } } });
  const lengths: number[] = [];
  const read = (token: string | null, answers: string[]) =>
    sendRequest({
      address: NO_HUB_ADDRESS,
      token: () => Promise.resolve(token),
      signal: vi.fn(),
      timeoutMs: 10_000,
      fetch: () => Promise.resolve(new Response(answers.shift())),
    }, query, {}, (characters) => lengths.push(characters));

  await expect(read(null, [unsupported])).resolves.toMatchObject({ ok: false, error: { legacyHistory: true } });
  expect(lengths).toEqual([]);
  await expect(read('operator', [unsupported, reply])).resolves.toMatchObject({ ok: true });
  expect(lengths).toEqual([reply.length]);
  await expect(read(null, [reply])).resolves.toMatchObject({ ok: true });
  expect(lengths).toEqual([reply.length, reply.length]);
});

it('SF-239: a page of a browser says with each request whether a person is there; an app says nothing', async () => {
  const sent: (string | null)[] = [];
  let there = true;
  const send: typeof fetch = (_input, init) => {
    sent.push(new Headers(init?.headers).get('anima-attended'));
    return graphQLAnswer({ data: { me: { username: 'op' } } })();
  };
  const options = { address: NO_HUB_ADDRESS, token: () => Promise.resolve(null), fetch: send };
  const page = createRequestHub({ ...options, attended: () => there });
  await page.request(ME, {});
  there = false;
  await page.request(ME, {});
  await createRequestHub(options).request(ME, {});
  expect(sent).toEqual(['yes', 'no', null]);
});
