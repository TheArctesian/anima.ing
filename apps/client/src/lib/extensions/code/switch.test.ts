// @vitest-environment jsdom
import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import Guard from '../../../routes/code/+layout.svelte';
import { extensionsApi, type Extension } from '../api';
import { fakeHub, FIXTURE_EXTENSIONS } from '../extensions.fixture';
import { ExtensionsStore } from '../store.svelte';

const mocks = vi.hoisted(() => ({ goto: vi.fn(() => Promise.resolve()), store: undefined as unknown }));

vi.mock('$app/navigation', () => ({ goto: mocks.goto }));
vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
vi.mock('../store.svelte', async (importOriginal) => ({ ...(await importOriginal<typeof import('../store.svelte')>()), useExtensions: () => mocks.store }));

const HUB = 'https://hub.example';
const CODE: Extension = { key: 'code', name: 'Code', built: true, fixed: false, on: false, needs: [], worksWith: [], neededBy: [] };
const listing = (on: boolean) => [...FIXTURE_EXTENSIONS, { ...CODE, on }];
const storeOf = (hub = fakeHub(), origin = HUB) => new ExtensionsStore(extensionsApi(hub), origin);

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => { localStorage.clear(); });
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  mocks.goto.mockClear();
  document.body.replaceChildren();
});

function open(store: ExtensionsStore): void {
  mocks.store = store;
  app = mount(Guard, { target: document.body, props: { children: createRawSnippet(() => ({ render: () => '<p>The Code page</p>' })) } });
  flushSync();
}

it('EXT-023: an address of Code opens Extensions once the hub said that Code is off', async () => {
  const store = storeOf(fakeHub(listing(false)));
  await store.load();
  open(store);
  expect(mocks.goto).toHaveBeenCalledWith('/extensions', { replaceState: true });
  expect(document.body.textContent).not.toContain('The Code page');
});

it('EXT-023: a hub that does not answer, or does not list Code, hides nothing', async () => {
  const silent = storeOf();
  silent.status = 'failed';
  expect(silent.codeOn).toBe(true);
  const older = storeOf(fakeHub());
  await older.load();
  open(older);
  expect(mocks.goto).not.toHaveBeenCalled();
  expect(document.body.textContent).toContain('The Code page');
});

it('EXT-023: the next start goes by the last answer of the same hub, and waits for the hub before it leaves the page', async () => {
  await storeOf(fakeHub(listing(false))).load();
  const next = storeOf();
  expect(next.codeOn).toBe(false);
  expect(storeOf(fakeHub(), 'https://other.example').codeOn).toBe(true);
  open(next);
  expect(mocks.goto).not.toHaveBeenCalled();
});

it('EXT-023: a change of the switch counts at once and for the next start', async () => {
  const store = storeOf(fakeHub(listing(true)));
  await store.load();
  await store.set('code', false);
  expect(store.codeOn).toBe(false);
  expect(storeOf().codeOn).toBe(false);
});
