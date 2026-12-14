import { expect, it } from 'vitest';
import type { Hub, HubResult, Variables } from '$lib/hub/hub';
import { hostingApi } from './api';

const node = (id: string, enabled: boolean, metricsStale = false) => ({
  node: { id, name: id, status: 'UP', metricsSource: 'DAEMON', metricsStale, readings: null, ssh: { enabled } },
});

const PAGES: Readonly<Record<string, unknown>> = {
  '': { devices: { pageInfo: { hasNextPage: true, endCursor: 'c1' }, edges: [node('atlas', true), node('phone', false)] } },
  c1: { devices: { pageInfo: { hasNextPage: false, endCursor: null }, edges: [node('nas', true, true)] } },
};

function pagedHub(asked: (string | null)[]): Pick<Hub, 'request'> {
  const request = (_document: unknown, variables: Variables): Promise<HubResult<unknown>> => {
    const after = (variables as { after: string | null }).after;
    asked.push(after);
    return Promise.resolve({ ok: true, value: PAGES[after ?? ''] });
  };
  return { request: request as Hub['request'] };
}

it('H66: reads the SSH-enabled cohort across pages and keeps stale metrics independent of Up', async () => {
  const asked: (string | null)[] = [];
  const result = await hostingApi(pagedHub(asked)).machines();
  expect(result).toEqual({ ok: true, value: [
    { id: 'atlas', name: 'atlas', state: 'UP', metricsSource: 'DAEMON', metricsStale: false, readings: null },
    { id: 'nas', name: 'nas', state: 'UP', metricsSource: 'DAEMON', metricsStale: true, readings: null },
  ] });
  expect(asked).toEqual([null, 'c1']);
});

it('HSE-002: a refusal of the hub is the answer, with its words', async () => {
  const refused: Pick<Hub, 'request'> = { request: (() => Promise.resolve({ ok: false, error: { code: 'FORBIDDEN', message: 'No.' } })) as Hub['request'] };
  expect(await hostingApi(refused).machines()).toEqual({ ok: false, error: { code: 'FORBIDDEN', message: 'No.' } });
});
