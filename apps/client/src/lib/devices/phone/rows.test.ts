// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { CardDevice } from '../api';
import { device } from '../screen/screen.fixture.svelte';
import { endTransitionsAtOnce } from '../transitions.fixture';
import PhoneHead from './PhoneHead.svelte';
import { DEFAULT_QUERY } from '../query';
import { NAME_DEBOUNCE_MS } from '../toolbar/toolbar';
import { tallyOf } from '../list/look';
import PhoneRows from './PhoneRows.svelte';

endTransitionsAtOnce();

const KEYED = { enabled: true, hostKey: { fingerprintSha256: 'SHA256:abc' } };
const GROUPED = { sort: 'STATUS', statuses: [] } as const;

let app: ReturnType<typeof mount> | undefined;
afterEach(() => {
  if (app !== undefined) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function show(devices: CardDevice[], connected: string[] = []): HTMLElement {
  app = mount(PhoneRows, {
    target: document.body,
    props: {
      devices,
      beats: new Map(),
      query: GROUPED,
      onConnect: (shown: CardDevice, protocol: string) => {
        connected.push(`${shown.name} ${protocol}`);
      },
    },
  });
  flushSync();
  return document.body;
}

it('MOB-015: a row names its device and status, and opens the device page', () => {
  const page = show([device('a', { name: 'nas', status: 'DOWN' }), device('b', { name: 'pi', status: 'UP' })]);
  const rows = [...page.querySelectorAll('.dev')];
  expect(rows.map((row) => row.querySelector('.name')?.textContent)).toEqual(['nas', 'pi']);
  expect(rows[0]?.textContent).toContain('Down');
  expect(rows[1]?.querySelector('[aria-label="Up"]')).not.toBeNull();
  expect(rows[0]?.querySelector('a')?.getAttribute('href')).toBe('/devices/a');
});

it('D18: in the order of the hub, the devices that need a look have their own title and an edge', () => {
  const page = show([device('a', { name: 'nas', status: 'DOWN' }), device('b', { name: 'pi', status: 'UP' })]);
  expect([...page.querySelectorAll('h2')].map((title) => title.firstChild?.textContent)).toEqual(['Needs a look', 'Up']);
  expect(page.querySelector('.dev')?.getAttribute('data-edge')).toBe('down');
});

it('mockup 4: the button opens a session with the first protocol that the device has; a device with none has no button', () => {
  const connected: string[] = [];
  const page = show([device('a', { name: 'nas', ssh: KEYED }), device('b', { name: 'pi' })], connected);
  const buttons = [...page.querySelectorAll('button')];
  expect(buttons.map((button) => button.getAttribute('aria-label'))).toHaveLength(1);
  buttons[0]?.click();
  expect(connected).toEqual(['nas SSH']);
});

it('MOB-056: identifies handheld devices and respects a reported Linux distribution over the name', () => {
  const page = show([
    device('a', { name: 'iphone-old', kind: 'phone' }),
    device('b', { name: 'iPad', kind: 'tablet' }),
    device('c', { name: 'Bazzite', os: 'LINUX' }),
    device('d', { name: 'bazzite', os: 'LINUX', distribution: 'ubuntu' }),
    device('e', { name: 'bazzite-lab', os: 'LINUX' }),
  ]);
  expect([...page.querySelectorAll('.os')].map((mark) => mark.getAttribute('aria-label'))).toEqual(['Phone', 'Tablet', 'Bazzite', 'Ubuntu', 'Linux']);
});

it('keeps all available session actions icon-only with a distinct name and destination', () => {
  const connected: string[] = [];
  const page = show([device('a', {
    name: 'lab', ssh: KEYED, rdp: { enabled: true }, vnc: { enabled: true, username: null },
  })], connected);
  const actions = [...page.querySelectorAll('button')];
  expect(actions.map(button => button.getAttribute('aria-label'))).toEqual(['SSH to lab', 'RDP to lab', 'VNC to lab']);
  for (const button of actions) {
    expect(button.textContent?.trim()).toBe('');
    expect(button.querySelector('svg[aria-hidden="true"]')).not.toBeNull();
    button.click();
  }
  expect(connected).toEqual(['lab SSH', 'lab RDP', 'lab VNC']);
});

it('MOB-015: an immediate status tap submits the pending search once', () => {
  vi.useFakeTimers();
  try {
    const onQueryChange = vi.fn();
    const tally = tallyOf([{ status: 'DOWN' }, { status: 'UP' }]);
    app = mount(PhoneHead, {
      target: document.body,
      props: { items: undefined, query: DEFAULT_QUERY, tally, onQueryChange, onAddDevice: vi.fn() },
    });
    flushSync();
    const search = document.querySelector<HTMLInputElement>('input[type=search]');
    const down = document.querySelector<HTMLButtonElement>('.tally button');
    if (!search || !down) throw new Error('Missing phone filters');
    search.value = 'win';
    search.dispatchEvent(new Event('input', { bubbles: true }));
    vi.advanceTimersByTime(NAME_DEBOUNCE_MS - 1);
    down.click();
    expect(onQueryChange).toHaveBeenCalledWith({ ...DEFAULT_QUERY, name: 'win', statuses: ['DOWN'] });
    vi.advanceTimersByTime(NAME_DEBOUNCE_MS * 2);
    expect(onQueryChange).toHaveBeenCalledTimes(1);
  } finally {
    vi.useRealTimers();
  }
});
