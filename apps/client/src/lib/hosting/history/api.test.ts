import { parse } from 'graphql';
import { expect, it, vi } from 'vitest';
import { createRequestHub, NO_HUB_ADDRESS } from '$lib/hub/hub';
import { historyApi } from './api';

const message = 'Unknown argument "includeBack" on field "applicationWork" of type "Query".';

function fixture(answer: unknown, status = 200) {
  const sent: string[] = [];
  const token = vi.fn().mockResolvedValueOnce('first').mockResolvedValue('second');
  const hub = createRequestHub({
    address: NO_HUB_ADDRESS,
    token,
    fetch: (_, init) => {
      if (typeof init?.body !== 'string') throw new Error('Expected JSON');
      sent.push(init.body);
      const body = sent.length === 1 ? answer : { data: { applicationWork: { nodes: [] } } };
      return Promise.resolve(new Response(JSON.stringify(body), { status }));
    },
  });
  return { calls: historyApi(hub), sent, token };
}

it.each([200, 400])('H128: HTTP %i opts in then retries the exact query once for a pre-H128 schema with the same credential', async (status) => {
  const { calls, sent, token } = fixture({ errors: [{ message, locations: [{ line: 1, column: 12 }] }] }, status);
  await expect(calls.work('app')).resolves.toEqual({ ok: true, value: [] });
  expect(token).toHaveBeenCalledTimes(1);
  expect(sent).toHaveLength(2);
  expect(sent[0]).toContain('includeBack: true');
  expect(sent[1]).toBe(sent[0]?.replace(', includeBack: true', ''));
});

it.each([
  { errors: [{ message, extensions: { code: 'FORBIDDEN' } }] },
  { errors: [{ message }, { message: 'Other failure' }] },
  { errors: [{ message }], data: { applicationWork: { nodes: [] } } },
  { errors: [{ message }], extensions: { code: 'FORBIDDEN' } },
  { errors: [{ message, locations: [{ line: 1, column: 0 }] }] },
  { errors: [{ message, path: ['applicationWork'] }] },
  { errors: [{ message: 'Unknown argument "includeBack" on field "applicationHistorySummary" of type "Query".' }] },
])('H128: no retry on a refusal, mixed answer or unrelated validation error', async (answer) => {
  const { calls, sent } = fixture(answer);
  await expect(calls.work('app')).resolves.toMatchObject({ ok: false });
  expect(sent).toHaveLength(1);
});

it.each([401, 403, 500, 503])('H128: HTTP %i cannot negotiate a legacy history query', async (status) => {
  const { calls, sent } = fixture({ errors: [{ message }] }, status);
  await expect(calls.work('app')).resolves.toMatchObject({ ok: false });
  expect(sent).toHaveLength(1);
});

it('H128: a timeout never negotiates another query', async () => {
  const sent: unknown[] = [];
  const hub = createRequestHub({
    address: NO_HUB_ADDRESS,
    token: () => Promise.resolve('operator'),
    timeoutMs: 5,
    fetch: (_, init) => {
      sent.push(init?.body);
      return new Promise((_resolve, reject) => {
        init?.signal?.addEventListener('abort', () => reject(new DOMException('Aborted', 'AbortError')));
      });
    },
  });
  await expect(historyApi(hub).work('app')).resolves.toMatchObject({ ok: false });
  expect(sent).toHaveLength(1);
  expect(sent[0]).toContain('includeBack: true');
});

it('H128: the negotiated read preserves the original target and cursor when caller state changes', async () => {
  const query = parse(`
    query HostingApplicationWork($applicationId: ID!, $after: String) {
      applicationWork(applicationId: $applicationId, after: $after, includeBack: true) { nodes { id } }
    }
  `);
  const variables = { applicationId: 'original', after: 'cursor-one' };
  const sent: string[] = [];
  const hub = createRequestHub({
    address: NO_HUB_ADDRESS,
    token: () => Promise.resolve('operator'),
    fetch: (_, init) => {
      if (typeof init?.body !== 'string') throw new Error('Expected JSON');
      sent.push(init.body);
      variables.applicationId = 'other';
      variables.after = 'cursor-two';
      const body = sent.length === 1 ? { errors: [{ message }] } : { data: { applicationWork: { nodes: [] } } };
      return Promise.resolve(new Response(JSON.stringify(body)));
    },
  });
  await expect(hub.request(query, variables)).resolves.toMatchObject({ ok: true });
  expect(sent).toHaveLength(2);
  expect(sent[1]).toBe(sent[0]?.replace(', includeBack: true', ''));
});

it.each([200, 400])('H128: browser HTTP %i requires a fresh decision to read older history', async (status) => {
  const sent: string[] = [];
  const token = vi.fn().mockResolvedValue(null);
  const hub = createRequestHub({
    address: NO_HUB_ADDRESS, token,
    fetch: (_, init) => {
      if (typeof init?.body !== 'string') throw new Error('Expected JSON');
      sent.push(init.body);
      const error = { errors: [{ message }] };
      const answer = { data: { applicationWork: { nodes: [] } } };
      return Promise.resolve(Response.json(sent.length === 1 ? error : answer, { status }));
    },
  });
  const history = historyApi(hub);
  await expect(history.work('app')).resolves.toMatchObject({ ok: false, error: { code: 'unserved', legacyHistory: true } });
  expect(sent).toHaveLength(1);
  await expect(history.work('app', 'withoutRollbacks')).resolves.toEqual({ ok: true, value: [] });
  expect(token).toHaveBeenCalledTimes(2);
  expect(sent).toHaveLength(2);
  expect(sent[1]).toContain('HostingApplicationWorkLegacy');
  expect(sent[1]).not.toContain('includeBack');
});

it.each([undefined, 'withoutRollbacks'] as const)('H128: browser history %s never repeats a lost POST under an ambient cookie', async (mode) => {
  const fetch = vi.fn().mockRejectedValue(new TypeError('lost'));
  const hub = createRequestHub({ address: NO_HUB_ADDRESS, token: () => Promise.resolve(null), fetch });
  await expect(historyApi(hub).work('app', mode)).resolves.toMatchObject({ ok: false, error: { code: 'unreachable' } });
  expect(fetch).toHaveBeenCalledTimes(1);
});

it('H128: desktop history retries a lost connection with the original bearer', async () => {
  const seen: (string | null)[] = [];
  const token = vi.fn().mockResolvedValueOnce('first').mockResolvedValue('other');
  const hub = createRequestHub({
    address: NO_HUB_ADDRESS, token,
    fetch: (_, init) => {
      seen.push(new Headers(init?.headers).get('authorization'));
      return seen.length === 1 ? Promise.reject(new TypeError('lost')) : Promise.resolve(Response.json({ data: { applicationWork: { nodes: [] } } }));
    },
  });
  await expect(historyApi(hub).work('app')).resolves.toEqual({ ok: true, value: [] });
  expect(seen).toEqual(['Bearer first', 'Bearer first']);
});
