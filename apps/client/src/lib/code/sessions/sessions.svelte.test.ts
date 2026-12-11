import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { ReferencePage, SessionsApi } from './api';
import { aReference, NODES } from './sessions.fixture';
import { SESSIONS_POLL_MS, SessionsState } from './sessions.svelte';

const NOW = new Date('2026-12-08T08:00:00Z');
const page = (references = [aReference()]): HubResult<ReferencePage> => ({ ok: true, value: { references, nodes: NODES, after: null } });

function state(api: Partial<SessionsApi>): SessionsState {
  return new SessionsState({ references: vi.fn(() => Promise.resolve(page())), ...api } as SessionsApi, () => NOW);
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

it('THR-286: the imported sessions are read now and every 30 seconds until the screen stops watching', async () => {
  const references = vi.fn(() => Promise.resolve(page()));
  const sessions = state({ references });
  const stop = sessions.watch();
  await vi.advanceTimersByTimeAsync(0);
  expect(references).toHaveBeenCalledWith(true);
  expect(sessions.imported.map((reference) => reference.id)).toEqual(['ref-1']);
  expect(sessions.moment).toEqual(NOW);
  await vi.advanceTimersByTimeAsync(SESSIONS_POLL_MS);
  stop();
  await vi.advanceTimersByTimeAsync(SESSIONS_POLL_MS * 2);
  expect(references).toHaveBeenCalledTimes(2);
});

it('OD-THR148: an import puts the answer first, and importing it again does not double it', async () => {
  const sessions = state({ import: (id: string) => Promise.resolve({ ok: true as const, value: aReference({ id }) }) });
  await sessions.load();
  expect(await sessions.import('ref-2')).toBeNull();
  expect(await sessions.import('ref-2')).toBeNull();
  expect(sessions.imported.map((reference) => reference.id)).toEqual(['ref-2', 'ref-1']);
});

it('a forget takes the session out and closes it; a refusal keeps it and gives the words of the hub', async () => {
  let refuse = true;
  const sessions = state({ forget: () => Promise.resolve(refuse ? { ok: false as const, error: { code: 'FORBIDDEN' as const, message: 'Read only' } } : { ok: true as const, value: true }) });
  await sessions.load();
  sessions.chosen = 'ref-1';
  expect(await sessions.forget('ref-1')).toBe('Read only');
  expect(sessions.imported).toHaveLength(1);
  refuse = false;
  expect(await sessions.forget('ref-1')).toBeNull();
  expect(sessions.imported).toEqual([]);
  expect(sessions.chosen).toBeNull();
});
