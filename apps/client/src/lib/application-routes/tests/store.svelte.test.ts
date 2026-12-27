import { expect, it } from 'vitest';
import { RoutesStore } from '../store.svelte';
import { KEY_REFUSED, NO_SECOND_FACTOR, NO_SUCH_ROUTE, NOT_LINUX_ERROR, NOW, ROUTES, fakeCalls, route } from './routes.fixture';

const make = (calls = fakeCalls()) => ({ calls, store: new RoutesStore(calls, true, () => NOW) });

it('H21: the list is read once on open, and again on load', async () => {
  const { calls, store } = make();
  await store.open();
  await store.open();
  expect(calls.listAsked).toBe(1);
  expect(store.status).toBe('ready');
  expect(store.visible.map((each) => each.name)[0]).toBe('code.example.com');
  await store.load();
  expect(calls.listAsked).toBe(2);
});

it('H21: a list that the hub does not give keeps its reason', async () => {
  const { calls, store } = make();
  calls.listFails = { code: 'unreachable', message: 'The hub did not answer.' };
  await store.open();
  expect(store.status).toBe('failed');
  expect(store.problem).toBe('The hub did not answer.');
});

it('H21: a check keeps the state that the hub answers', async () => {
  const { calls, store } = make();
  await store.open();
  calls.checkAnswers.set('route-wiki', route({ id: 'route-wiki', name: 'wiki.example.com', proof: 'PROVEN', waitsFor: 'MACHINE_CONSENT' }));
  await store.check('route-wiki');
  expect(store.routes.find((each) => each.id === 'route-wiki')?.proof).toBe('PROVEN');
  expect(store.checking.size).toBe(0);
});

it('SF-232: a check that the hub refuses keeps the reason of the hub for that route only', async () => {
  const { calls, store } = make();
  await store.open();
  calls.checkFails = NO_SECOND_FACTOR;
  await store.check('route-vault');
  expect(store.checkProblems.get('route-vault')).toBe(NO_SECOND_FACTOR.message);
  expect(store.checkProblems.has('route-wiki')).toBe(false);
  calls.checkFails = undefined;
  await store.check('route-vault');
  expect(store.checkProblems.has('route-vault')).toBe(false);
});

it('R-366: the refusal of a hub that is not on Linux stops Check all and marks the hub', async () => {
  const { calls, store } = make();
  await store.open();
  calls.checkFails = NOT_LINUX_ERROR;
  await store.checkAll();
  expect(store.notLinux).toBe(true);
  expect(calls.checked).toEqual(['route-vault']);
});

it('H21: Check all checks each route in turn', async () => {
  const { calls, store } = make();
  await store.open();
  await store.checkAll();
  expect(calls.checked).toEqual(ROUTES.map((each) => each.id));
});

it('H21: a removal takes the route out of the list and shows the list again; a refused one changes nothing', async () => {
  const { calls, store } = make();
  await store.open();
  store.select('route-vault');
  calls.removeFails = KEY_REFUSED;
  expect((await store.remove('route-vault')).ok).toBe(false);
  expect(store.shown?.id).toBe('route-vault');
  calls.removeFails = undefined;
  expect((await store.remove('route-vault')).ok).toBe(true);
  expect(store.selected).toBeNull();
  expect(store.routes.map((each) => each.id)).not.toContain('route-vault');
});

it('H21: a route that the hub has no more leaves the list, as a removal does', async () => {
  const { calls, store } = make();
  await store.open();
  store.select('route-vault');
  calls.removeFails = NO_SUCH_ROUTE;
  expect((await store.remove('route-vault')).ok).toBe(false);
  expect(store.selected).toBeNull();
  expect(store.routes.map((each) => each.id)).not.toContain('route-vault');
});


it('H113: only a fresh read confirms that the exact route was removed', async () => {
  const { calls, store } = make();
  await store.open();
  store.select('route-vault');
  calls.remove = async (id) => ({ ok: true, value: id });
  expect((await store.remove('route-vault')).ok).toBe(true);
  expect(calls.listAsked).toBe(2);
  expect(store.pendingRemovals.has('route-vault')).toBe(true);
  expect(store.removalNote).toContain('still lists vault.example.com');
  calls.routes = [...calls.routes.filter((route) => route.id !== 'route-vault'), route({ id: 'route-replacement' })];
  await store.load();
  expect(store.pendingRemovals.has('route-vault')).toBe(false);
  expect(store.removalNote).toBe('Removed the route for vault.example.com (route-vault).');
  expect(store.routes.map((route) => route.id)).toEqual(expect.arrayContaining(['route-tracks', 'route-replacement']));
});

it('H113: a second confirmation cannot submit the same ID, and refusal allows a deliberate retry', async () => {
  const { calls, store } = make();
  await store.open();
  const requested: string[] = [];
  let release!: () => void;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  calls.remove = async id => {
    requested.push(id);
    await waiting;
    return { ok: false, error: KEY_REFUSED };
  };
  const first = store.remove('route-vault');
  const duplicate = store.remove('route-vault');
  expect(requested).toEqual(['route-vault']);
  expect(store.removing.has('route-vault')).toBe(true);
  release();
  expect(await first).toEqual({ ok: false, error: KEY_REFUSED });
  expect(await duplicate).toMatchObject({ ok: false, error: { code: 'CONFLICT' } });
  expect(store.removing.has('route-vault')).toBe(false);
  await store.remove('route-vault');
  expect(requested).toEqual(['route-vault', 'route-vault']);
});

it('H113: a stale removal read cannot discard a newly added route or its selection', async () => {
  const { calls, store } = make();
  await store.open();
  const snapshot = calls.list();
  let release!: () => void;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  calls.list = async () => {
    await waiting;
    return snapshot;
  };
  const read = store.load(true);
  const created = route({ id: 'new', name: 'new.example.test' });
  store.added({ route: created, sameSiteAsHub: true });
  release();
  await read;
  expect(store.shown).toEqual(created);
  expect(store.sameSiteAsHub.has(created.id)).toBe(true);
  calls.routes = [...calls.routes, created];
  calls.list = () => Promise.resolve({ ok: true, value: { routes: calls.routes, deviceNames: store.deviceNames } });
  await store.load(true);
  expect(store.routes.filter(item => item.id === created.id)).toHaveLength(1);
});

it('H113: only a transport failure can retain a ready inventory during removal verification', async () => {
  const { calls, store } = make();
  await store.open();
  store.select('route-tracks');
  calls.listFails = { code: 'unreachable', message: 'No answer.' };
  await store.remove('route-vault');
  expect(store.status).toBe('ready');
  expect(store.shown?.id).toBe('route-tracks');
  expect(store.removalNote).toContain('Showing the last inventory');
  expect((await store.remove('route-vault')).ok).toBe(false);
  expect(calls.removed).toEqual(['route-vault']);
  calls.listFails = KEY_REFUSED;
  await store.load(true);
  expect(store.status).toBe('failed');
  expect(store.problem).toBe(KEY_REFUSED.message);
  expect(store.removalNote).not.toContain('Showing the last inventory');
});
