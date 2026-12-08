import { afterEach, describe, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { ThreadSummary } from '../../mobile/api';
import type { NodesRead } from './api';
import { NodesState } from './remote.svelte';
import type { ListedNode } from './tag';

const MAC: ListedNode = { id: 'mac', name: 'MacBook Pro', os: 'MACOS', distribution: null, status: 'UP', here: false };
const SUMMARY = { id: 't1', deviceId: 'mac', program: 'codex', state: 'working', title: 'Notes', activityAt: '2026-12-07T14:30:00Z', repository: null } as ThreadSummary;

function reading(nodes: HubResult<readonly ListedNode[]>, threads: HubResult<readonly ThreadSummary[]>, here: string | null = 'here'): NodesRead {
  const page = threads.ok ? { ok: true as const, value: { nodes: [...threads.value], pageInfo: { hasNextPage: false, endCursor: null } } } : threads;
  return { api: { inbox: () => Promise.resolve(page) } as unknown as NodesRead['api'], nodes: () => Promise.resolve(nodes), here: () => here, connection: () => 'connected' };
}

afterEach(() => {
  vi.useRealTimers();
});

describe('TH183: what the inbox knows of the other nodes', () => {
  it('reads the nodes and their threads, and knows this computer by the ID the page found', async () => {
    const state = new NodesState();
    const stop = state.watch(reading({ ok: true, value: [MAC, { ...MAC, id: 'here', name: 'framework' }] }, { ok: true, value: [SUMMARY] }));
    await vi.waitFor(() => { expect(state.summaries).toHaveLength(1); });
    expect(state.reading).toBe(true);
    expect(state.hereTag).toEqual({ id: 'here', name: 'framework', here: true });
    expect(state.nodes.find((node) => node.id === 'mac')?.here).toBe(false);
    stop();
    expect(state.reading).toBe(false);
  });

  it('keeps the rows it has and says why when a read fails', async () => {
    const state = new NodesState();
    const stop = state.watch(reading({ ok: true, value: [MAC] }, { ok: true, value: [SUMMARY] }));
    await vi.waitFor(() => { expect(state.summaries).toHaveLength(1); });
    stop();
    const failing = new NodesState();
    const stopFailing = failing.watch(reading({ ok: false, error: { code: 'UNAVAILABLE', message: 'The hub did not answer.' } }, { ok: true, value: [SUMMARY] }));
    await vi.waitFor(() => { expect(failing.problem).toBe('The hub did not answer.'); });
    expect(failing.summaries).toHaveLength(1);
    stopFailing();
  });

  it('knows no computer of its own while the page has not found it', async () => {
    const state = new NodesState();
    const stop = state.watch(reading({ ok: true, value: [MAC] }, { ok: true, value: [] }, null));
    await vi.waitFor(() => { expect(state.devices).toHaveLength(1); });
    expect(state.hereTag).toBeNull();
    stop();
  });
});
