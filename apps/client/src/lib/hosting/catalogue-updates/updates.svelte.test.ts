// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { container } from '$lib/containers/containers.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { HubResult } from '$lib/hub/hub';
import { fakeHosting } from '../hosting.fixture';
import HostingList from '../HostingList.svelte';
import { HostingStore } from '../store.svelte';
import type { CatalogueApplication, CatalogueUpdateCalls } from './api';

const DIFF = '--- installed/compose.yaml\n+++ offered/compose.yaml\n@@ -1,3 +1,3 @@\n services:\n   app:\n-    image: dawarich@sha256:0\n+    image: dawarich@sha256:1\n';
const DAWARICH: CatalogueApplication = {
  applicationId: 'app-1', entryId: 'dawarich', name: 'Dawarich', version: '1.22.0', revision: 1, state: 'UPDATE', deprecated: null,
  update: { version: '1.23.0', revision: 1, notes: [{ version: '1.23.0', note: 'The database moves to PostgreSQL 17.' }], changes: [{ file: 'compose.yaml', diff: DIFF }] },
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

interface Asked { ignored: string[]; undone: string[] }

function calls(applications: readonly CatalogueApplication[], asked: Asked, refusal = ''): CatalogueUpdateCalls {
  const answer = (): HubResult<null> => (refusal === '' ? { ok: true, value: null } : { ok: false, error: { code: 'CONFLICT', message: refusal } });
  return {
    read: (machineId) => Promise.resolve({ ok: true, value: machineId === 'm-pop' ? applications : [] }),
    ignore: (_machine, entry, version) => { asked.ignored.push(`${entry} ${version}`); return Promise.resolve(answer()); },
    undo: (_machine, entry) => { asked.undone.push(entry); return Promise.resolve(answer()); },
  };
}

async function open(applications: readonly CatalogueApplication[], asked: Asked = { ignored: [], undone: [] }, refusal = ''): Promise<void> {
  const fake = fakeHosting();
  const managed = container({ id: 'e'.repeat(64), name: 'dawarich_app', image: 'freikin/dawarich', composeProject: null, composeService: null, composeProjectState: null, managedApplicationId: 'app-1' });
  const store = new HostingStore({ ...fake, catalogueUpdates: calls(applications, asked, refusal), containers: (id) => Promise.resolve({ ok: true, value: id === 'm-pop' ? [managed] : [] }) });
  app = mount(HostingList, { target: document.body, props: { store } });
  await store.load();
  await settle();
}

const button = (label: string) => [...document.querySelectorAll<HTMLButtonElement>('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent.trim()) === label);

it('H317, H320: Update to opens the notes and the diff of the recipe; nothing is sent until Ignore', async () => {
  const asked = { ignored: [], undone: [] };
  await open([DAWARICH], asked);
  button('Update to 1.23.0')?.click();
  await settle();
  const dialog = document.querySelector('[role="dialog"]');
  expect(dialog?.textContent).toContain('Update Dawarich to 1.23.0');
  expect(dialog?.textContent).toContain('The database moves to PostgreSQL 17.');
  expect(dialog?.querySelector('.removed')?.textContent).toBe('-    image: dawarich@sha256:0');
  expect(dialog?.querySelector('.added')?.textContent).toBe('+    image: dawarich@sha256:1');
  expect(asked.ignored).toEqual([]);
  button('Ignore')?.click();
  await settle();
  expect(asked.ignored).toEqual(['dawarich 1.23.0']);
  expect(document.querySelector('[role="dialog"]')).toBeNull();
  expect(document.body.textContent).toContain('1.23.0 ignored');
  expect(button('Update to 1.23.0')).toBeUndefined();
});

it('H317: Undo offers the ignored version again, and a refusal of the hub stays beside it', async () => {
  const asked = { ignored: [], undone: [] };
  await open([{ ...DAWARICH, state: 'SKIPPED' }], asked);
  button('Offer the update of Dawarich again')?.click();
  await settle();
  expect(asked.undone).toEqual(['dawarich']);
  expect(button('Update to 1.23.0')).not.toBeUndefined();
  if (app !== undefined) await unmount(app);
  document.body.replaceChildren();
  await open([{ ...DAWARICH, state: 'SKIPPED' }], { ignored: [], undone: [] }, 'No device has this ID.');
  button('Offer the update of Dawarich again')?.click();
  await settle();
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('No device has this ID.');
});

it('H317: a deprecated entry links to its replacement, and an entry that left the catalogue keeps running with one line', async () => {
  const deprecated = { ...DAWARICH, state: 'UP_TO_DATE' as const, update: null, deprecated: { note: 'The project stopped.', replacement: { id: 'immich', name: 'Immich' } } };
  await open([deprecated]);
  expect(document.body.textContent).toContain('Deprecated: The project stopped.');
  const link = [...document.querySelectorAll('a')].find((each) => each.textContent === 'Use Immich');
  expect(link?.getAttribute('href')).toMatch(/\/hosting\/catalogue\?entry=immich$/);
  if (app !== undefined) await unmount(app);
  document.body.replaceChildren();
  await open([{ ...DAWARICH, state: 'LEFT_CATALOGUE', update: null }]);
  expect(document.body.textContent).toContain('No longer in the catalogue. It keeps running, with no updates.');
  expect(button('Update to 1.23.0')).toBeUndefined();
  expect(document.body.textContent).not.toContain('Remove Dawarich');
});
