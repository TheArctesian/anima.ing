// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import type { ImageUpdate } from '$lib/containers/api';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubResult } from '$lib/hub/hub';
import { fakeHosting } from '../hosting.fixture';
import HostingList from '../HostingList.svelte';
import { HostingStore } from '../store.svelte';
import type { SkipCalls } from './api';

const NEWER = `sha256:${'c'.repeat(64)}`;
const WATCHTOWER: ImageUpdate = {
  containerId: 'c'.repeat(64), container: 'watchtower', image: 'containrrr/watchtower', state: 'NEWER_IMAGE', reason: null,
  localDigest: `sha256:${'a'.repeat(64)}`, registryDigest: NEWER,
};

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) await Promise.resolve();
  flushSync();
}

async function open(skips: SkipCalls): Promise<HostingStore> {
  const store = new HostingStore({ ...fakeHosting([WATCHTOWER]), skips });
  app = mount(HostingList, { target: document.body, props: { store } });
  await store.load();
  await store.checkUpdates();
  flushSync();
  return store;
}

const button = (label: string) => document.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
const row = () => document.querySelector('#hosting-row-m-pop\\/container\\/' + 'c'.repeat(64))?.textContent ?? '';

it('HOST-056: Ignore beside a newer image skips it at the hub, and Undo lists it again', async () => {
  const asked: string[] = [];
  const store = await open({
    skip: (machine, image, digest) => { asked.push(`skip ${machine} ${image} ${digest}`); return Promise.resolve({ ok: true, value: null }); },
    unskip: (machine, image) => { asked.push(`unskip ${machine} ${image}`); return Promise.resolve({ ok: true, value: true }); },
  });
  expect(row()).toContain('Newer image');
  button('Ignore this update for watchtower')?.click();
  await settle();
  expect(asked).toEqual([`skip m-pop containrrr/watchtower ${NEWER}`]);
  expect(row()).toContain('Update ignored');
  expect(store.places.find((place) => place.id === 'm-pop')?.updates[0]?.state).toBe('SKIPPED');
  button('Show the update for watchtower again')?.click();
  await settle();
  expect(asked).toEqual([`skip m-pop containrrr/watchtower ${NEWER}`, 'unskip m-pop containrrr/watchtower']);
  expect(row()).toContain('Newer image');
});

it('HOST-056: a refusal of the hub stays beside the update, which is still listed', async () => {
  const refused: HubResult<null> = { ok: false, error: { code: 'VALIDATION', message: 'The hub cannot read newer images of this image.', fields: [] } };
  await open({ skip: () => Promise.resolve(refused), unskip: () => Promise.resolve({ ok: true, value: false }) });
  button('Ignore this update for watchtower')?.click();
  await settle();
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('The hub cannot read newer images of this image.');
  expect(row()).toContain('Newer image');
});

it('HOST-056: a client whose hub takes no skip shows no Ignore', async () => {
  const store = new HostingStore(fakeHosting([WATCHTOWER]));
  app = mount(HostingList, { target: document.body, props: { store } });
  await store.load();
  await store.checkUpdates();
  flushSync();
  expect(row()).toContain('Newer image');
  expect(button('Ignore this update for watchtower')).toBeNull();
});
