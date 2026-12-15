import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeEach, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { endTransitionsAtOnce } from '$lib/devices/transitions.fixture';
import Page from '../+page.svelte';
import { parseDeviceId } from '../device-id';
import { ID, answers, route } from '../page.fixture.svelte';

// The device page's neighbours as every test of the page sees them. A test file imports this module before
// anything that reaches the page, so these mocks are in place when the page loads.
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));
vi.mock('$lib/hub/context', () => ({ useHub: () => current.hub }));
vi.mock('$lib/sessions/sessions.svelte', () => ({
  useSessions: () => ({ openSession: (request: unknown) => current.opened.push(request), openWeb: (request: unknown) => current.opened.push(request) }),
}));
vi.mock('$app/navigation', () => ({
  goto: (href: string, options: unknown) => {
    current.goto.push([href, options]);
    return Promise.resolve();
  },
}));
vi.mock('$app/state', () => ({
  page: {
    get url() {
      return new URL(`/devices/${route.param}${route.search}`, 'http://localhost');
    },
    get params() {
      return { id: route.param };
    },
    get state() {
      return route.state;
    },
  },
}));

/** What the page asked of its neighbours: the hub it talks to, where it went, which sessions it opened. */
export const current = { hub: undefined as unknown, goto: [] as [string, unknown][], opened: [] as unknown[] };

endTransitionsAtOnce();

let app: ReturnType<typeof mount> | undefined;

export async function settle(): Promise<void> {
  for (let turn = 0; turn < 8; turn += 1) await tick();
  flushSync();
}

/** Mounts the page for `route.param` on the hub in `current.hub`, and waits until it is quiet. */
export async function mountPage(): Promise<void> {
  app = mount(Page, { target: document.body, props: { data: { id: parseDeviceId(route.param) } } });
  await settle();
}

export async function unmountPage(): Promise<void> {
  if (app) await unmount(app);
  app = undefined;
}

export async function show(hubAnswers = answers(), search = ''): Promise<ReturnType<typeof fakeHub>> {
  route.search = search;
  const fake = fakeHub(hubAnswers);
  current.hub = fake.hub;
  await mountPage();
  return fake;
}

/** Private-use characters in the text are icon glyphs. */
export function button(label: string, within = 'body'): HTMLButtonElement {
  const found = [...document.querySelectorAll<HTMLButtonElement>(`${within} button`)].find(
    (candidate) => candidate.textContent.replace(/\p{Co}/gu, '').trim() === label || candidate.getAttribute('aria-label') === label,
  );
  if (!found) throw new Error(`no button ${label}`);
  return found;
}

beforeEach(() => {
  current.goto = [];
  current.opened = [];
  route.param = ID;
  route.state = {};
});

afterEach(async () => {
  await unmountPage();
  document.body.replaceChildren();
});
