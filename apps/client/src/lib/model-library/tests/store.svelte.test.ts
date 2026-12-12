import { expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import type { ModelManifest } from '../api';
import { MANIFESTS } from '../fixtures/library';
import { LibraryStore } from '../store.svelte';
import { fakeLibrary } from './library.fixture';

const make = (calls = fakeLibrary()) => ({ calls, store: new LibraryStore(calls) });

it('FIT-005: the first model is selected with its variant that fits best, and each machine has its row', async () => {
  const { store } = make();
  await store.load();
  expect([store.status, store.selected, store.variant]).toEqual(['ready', 'llama3.3', 'llama3.3:70b-q4_k_m']);
  store.select('qwen3');
  expect(store.variant).toBe('qwen3:8b-q4_k_m');
  expect(store.machines.map((fit) => fit.place.name)).toEqual(['nas', 'pop-os']);
  expect(store.target?.place.name).toBe('pop-os');
});

it('FIT-005: Fits a machine leaves out a model with no variant that runs anywhere', async () => {
  const { store } = make();
  await store.load();
  store.onlyFitting = true;
  expect(store.shown.map((model) => model.name)).toEqual(['qwen3']);
});

it('FIT-004: a variant that fits no machine has no Pull, and a new context reads the fits again', async () => {
  const { calls, store } = make();
  await store.load();
  expect(store.target).toBeNull();
  await store.setContext(32768);
  expect(calls.contexts).toEqual([null, null, 32768, 32768]);
  expect(store.selected).toBe('llama3.3');
});

it('PULL-001: Pull names the machine with the best fit; a refusal keeps the words of the hub', async () => {
  const { calls, store } = make();
  await store.load();
  store.select('qwen3');
  const target = store.target;
  if (target === null) throw new Error('qwen3 fits pop-os');
  await store.pull(target);
  expect(calls.pulls).toEqual([['m-pop-os', 'qwen3:8b-q4_k_m']]);
  expect(store.pulled).toBe('qwen3:8b-q4_k_m to pop-os');
  calls.pullFails = { code: 'VALIDATION', message: 'The input is not valid.', fields: [{ field: 'deviceId', message: 'the machine never asked this hub for work' }] };
  await store.pull(target);
  expect([store.refusal, store.pulled]).toEqual(['The machine never asked this hub for work.', '']);
});

it('H93: an earlier manifest cannot replace the files of the model now selected', async () => {
  const calls = fakeLibrary();
  let finishEarlier: ((result: HubResult<ModelManifest | null>) => void) | undefined;
  const earlier = new Promise<HubResult<ModelManifest | null>>((resolve) => { finishEarlier = resolve; });
  const show = calls.model;
  calls.model = (name) => name === 'llama3.3' ? earlier : show(name);
  const store = new LibraryStore(calls);
  await store.load();
  store.select('qwen3');
  await vi.waitFor(() => expect(store.manifest).toEqual({ status: 'ready', model: MANIFESTS['qwen3'] }));

  finishEarlier?.({ ok: true, value: MANIFESTS['llama3.3'] ?? null });
  await earlier;
  expect(store.manifest).toEqual({ status: 'ready', model: MANIFESTS['qwen3'] });
  expect(store.variant).toBe('qwen3:8b-q4_k_m');
});

it('H70 filters fit at the Hub and never substitutes a peer target with better fit', async () => {
  const calls = fakeLibrary();
  const store = new LibraryStore(calls, 'm-nas');
  await store.load();
  store.select('qwen3');
  expect(calls.devices).toEqual(['m-nas', 'm-nas']);
  expect(store.machines.map((fit) => fit.place.name)).toEqual(['nas']);
  expect(store.target?.place.id).toBe('m-nas');

  const peer = (await calls.fits('qwen3', null));
  if (!peer.ok || peer.value[0] === undefined) throw new Error('expected a peer estimate');
  expect(await store.pull(peer.value[0])).toMatchObject({ ok: false });
  expect(calls.pulls).toEqual([]);
  const comparison = { address: 'qwen3:8b-q4_k_m', deviceId: 'm-nas', contextTokens: 4096 };
  expect(await store.compareFit({ ...comparison, deviceId: 'm-pop-os' })).toMatchObject({ ok: false });
  expect(await store.compareFit(comparison)).toMatchObject({ ok: true, value: { place: { id: 'm-nas' } } });
  expect(calls.comparisons).toEqual([comparison]);

  await store.setContext(32768);
  expect(calls.devices.slice(-2)).toEqual(['m-nas', 'm-nas']);
  store.select('llama3.3');
  expect(store.machines).toEqual([]);
  expect(store.target).toBeNull();
});
