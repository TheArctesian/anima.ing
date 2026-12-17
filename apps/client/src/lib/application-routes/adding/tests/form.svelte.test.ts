// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import RoutesSection from '../../RoutesSection.svelte';
import { RoutesStore } from '../../store.svelte';
import { NOW, fakeCalls } from '../../tests/routes.fixture';
import { fakeAdd, type FakeAdd } from './adding.fixture';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;
let adder: FakeAdd;

beforeEach(() => {
  installAnimations();
  adder = fakeAdd();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let turn = 0; turn < 6; turn += 1) await Promise.resolve();
  flushSync();
}

const text = () => document.body.textContent;
const button = (label: string) => [...document.querySelectorAll<HTMLButtonElement>('button')].find((each) => each.textContent.trim() === label);
const radio = (label: string) => [...document.querySelectorAll<HTMLElement>('[role="radio"]')].find((each) => each.textContent.trim().startsWith(label));
const choice = (line: string) => [...document.querySelectorAll<HTMLLabelElement>('label')].find((each) => each.textContent.includes(line))?.querySelector('input');
const field = (label: string) => {
  const id = [...document.querySelectorAll('label')].find((each) => each.textContent.trim() === label)?.getAttribute('for') ?? '';
  return document.getElementById(id) as HTMLInputElement | HTMLSelectElement | null;
};

function type(label: string, value: string): void {
  const control = field(label);
  if (control === null) throw new Error(`no field ${label}`);
  control.value = value;
  control.dispatchEvent(new Event(control instanceof HTMLSelectElement ? 'change' : 'input', { bubbles: true }));
  flushSync();
}

async function openForm(hosted: boolean): Promise<RoutesStore> {
  const store = new RoutesStore(fakeCalls(), hosted, () => NOW);
  app = mount(RoutesSection, { target: document.body, props: { store, adder, now: () => NOW } });
  await settle();
  button('Add a route')?.click();
  await settle();
  return store;
}

async function submit(): Promise<void> {
  button('Add route')?.click();
  await settle();
}

it('H21: a web route goes to a chosen application and port, is private first, and opens with its DNS records', async () => {
  const store = await openForm(true);
  expect(text()).toContain('Add a route');
  choice('nas · TCP port 3000')?.click();
  type('Name', 'Wiki.example.com');
  await submit();
  expect(adder.sent).toEqual([{ name: 'wiki.example.com', applicationId: 'app-wiki', deviceId: 'device-nas', kind: 'WEB', access: 'PRIVATE', port: 3000, listenPort: null, protocol: null, redirectTo: null }]);
  expect(store.selected).toBe('route-new');
  expect(document.querySelector('aside h2')?.textContent).toBe('wiki.example.com');
});

it('H21: Add route names what is missing and asks nothing of the hub', async () => {
  await openForm(true);
  await submit();
  expect(text()).toContain('Choose an application.');
  expect(adder.sent).toEqual([]);
});

it('OD-HOST-47: a hosted hub offers no stream and says why', async () => {
  await openForm(true);
  expect(radio('TCP stream')).toBeUndefined();
  expect(text()).toContain('Needs a hub that you host');
});

it('H110: a public TCP stream reviews exact ports and protocol before one add', async () => {
  await openForm(false);
  radio('TCP stream')?.click();
  flushSync();
  choice('atlas · TCP port 993')?.click();
  type('Name', 'mail.example.com');
  type('Port of the hub', '9993');
  radio('Public')?.click();
  flushSync();
  button('Review route')?.click();
  await settle();
  expect(text()).toContain('A public stream needs a protocol.');
  type('Protocol', 'imaps');
  button('Review route')?.click();
  await settle();
  const review = document.querySelector('[aria-labelledby="route-review"]');
  expect(review?.textContent).toContain('Review TCP stream');
  expect(review?.textContent).toContain('Public · internet');
  expect(review?.textContent).toContain('Hub listen port9993');
  expect(review?.textContent).toContain('Application port993');
  expect(review?.textContent).toContain('Protocolimaps');
  expect(adder.sent).toEqual([]);
  await submit();
  expect(adder.sent).toHaveLength(1);
  expect(adder.sent[0]).toMatchObject({ kind: 'TCP_STREAM', access: 'PUBLIC', port: 993, listenPort: 9993, protocol: 'imaps' });
});

it('H40: a UDP stream lists only the UDP ports', async () => {
  await openForm(false);
  radio('UDP stream')?.click();
  flushSync();
  expect(choice('atlas · UDP port 51820')).toBeDefined();
  expect(choice('nas · TCP port 3000')).toBeUndefined();
});

it('H110: editing a reviewed HTTPS destination submits only the revised redirect', async () => {
  await openForm(true);
  radio('Redirect')?.click();
  flushSync();
  choice('nas')?.click();
  type('Name', 'old.example.com');
  type('Redirect to', 'https://new.example.com/Old');
  button('Review route')?.click();
  await settle();
  expect(text()).toContain('Review redirect');
  expect(text()).toContain('https://new.example.com/Old');
  expect(text()).toContain('app-wiki');
  expect(adder.sent).toEqual([]);
  button('Back to edit')?.click();
  await settle();
  type('Redirect to', 'https://new.example.com/Guide');
  button('Review route')?.click();
  await settle();
  expect(text()).not.toContain('https://new.example.com/Old');
  await submit();
  expect(adder.sent).toEqual([{ name: 'old.example.com', applicationId: 'app-wiki', deviceId: 'device-nas', kind: 'REDIRECT', access: 'PRIVATE', port: null, listenPort: null, protocol: null, redirectTo: 'https://new.example.com/Guide' }]);
});

it('SF-232: a refusal of the hub stays on the form in its words', async () => {
  adder.addFails = { code: 'FORBIDDEN', message: 'Turn on the second factor of the account before a route is added or checked.' };
  await openForm(false);
  choice('nas · TCP port 3000')?.click();
  type('Name', 'wiki.example.com');
  await submit();
  expect(text()).toContain('The hub did not add the route');
  expect(text()).toContain('Turn on the second factor');
});

it('SF-227: a name that shares a domain with the hub opens with the warning', async () => {
  adder.sameSiteAsHub = true;
  await openForm(true);
  choice('nas · TCP port 3000')?.click();
  type('Name', 'wiki.hub.example.com');
  await submit();
  expect(text()).toContain('This name shares a domain with the hub');
});

it('H21: Cancel goes back to the list; a list of applications that fails shows its reason', async () => {
  adder.targetsFail = { code: 'unreachable', message: 'The hub did not answer.' };
  const store = await openForm(true);
  expect(text()).toContain('The hub did not answer.');
  button('Routes')?.click();
  flushSync();
  expect(store.adding).toBe(false);
});
