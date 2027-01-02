import { expect, it } from 'vitest';
import { extensionsApi, type Extension } from '$lib/extensions/api';
import { fakeHub, FIXTURE_EXTENSIONS } from '$lib/extensions/extensions.fixture';
import { ExtensionsStore } from '$lib/extensions/store.svelte';

const VOICE: Extension = { key: 'voice', name: 'Voice control', built: true, fixed: false, on: false, needs: [], worksWith: [], neededBy: [] };
const storeOf = (on?: boolean) => {
  const hub = fakeHub(on === undefined ? FIXTURE_EXTENSIONS : [...FIXTURE_EXTENSIONS, { ...VOICE, on }]);
  return { hub, store: new ExtensionsStore(extensionsApi(hub)) };
};

it('EXT-025: only a hub that says off hides voice control and ends the listening', async () => {
  const { store } = storeOf(false);
  expect([store.voiceOn, store.voiceSetOff]).toEqual([false, false]);
  await store.load();
  expect([store.voiceOn, store.voiceSetOff]).toEqual([false, true]);
});

it('EXT-025: a hub that does not answer, or does not list voice control, hides nothing and stops nothing', async () => {
  const { store: silent } = storeOf();
  silent.status = 'failed';
  const { store: older } = storeOf();
  await older.load();
  for (const store of [silent, older]) expect([store.voiceOn, store.voiceSetOff]).toEqual([true, false]);
});

it('EXT-025: a switch-off that the hub refuses does not end the listening', async () => {
  const { hub, store } = storeOf(true);
  await store.load();
  hub.refuse = { code: 'CONFLICT', message: 'No.' };
  const change = store.set('voice', false);
  expect([store.voiceOn, store.voiceSetOff]).toEqual([false, false]);
  await change;
  expect([store.voiceOn, store.voiceSetOff]).toEqual([true, false]);
  hub.refuse = null;
  await store.set('voice', false);
  expect(store.voiceSetOff).toBe(true);
});
