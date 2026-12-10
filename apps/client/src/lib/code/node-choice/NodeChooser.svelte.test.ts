// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import type { NodesRead } from './api';
import NodeChooser from './NodeChooser.svelte';
import Harness from './NodeChooserHarness.svelte';

let app: ReturnType<typeof mount> | undefined;

beforeAll(() => {
  window.matchMedia = (query: string) => ({ matches: false, media: query, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
});

afterEach(() => {
  if (app) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

const READ: NodesRead = () =>
  Promise.resolve({
    ok: true,
    value: {
      here: { name: 'framework', os: 'LINUX' },
      devices: [
        { id: 'd1', name: 'pop-os', os: 'LINUX', status: 'UP' },
        { id: 'd2', name: 'Old NAS', os: 'OTHER', status: 'DOWN' },
      ],
    },
  });

async function open(read: NodesRead, choose: (device: string) => void): Promise<void> {
  app = mount(Harness, { target: document.body, props: { read, choose } });
  flushSync();
  document.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]')?.click();
  for (let round = 0; round < 3; round += 1) {
    await tick();
    flushSync();
  }
}

const rows = (): HTMLButtonElement[] => [...document.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]')];

it('TH182 shows no chooser on a page that gave no hub context', () => {
  app = mount(NodeChooser, { target: document.body });
  flushSync();
  expect(document.body.textContent?.trim()).toBe('');
});

it('TH182 shows this computer by its name, and lists the nodes with their state when opened', async () => {
  await open(READ, () => undefined);
  expect(document.querySelector('button[aria-haspopup="menu"]')?.textContent).toContain('framework');
  expect(rows().map((row) => row.textContent?.replace(/\s+/g, ' ').trim())).toEqual(['framework this computer Up', 'pop-os Up', 'Old NAS Down']);
});

it('TH182 cannot choose a node that is down', async () => {
  const choose = vi.fn();
  await open(READ, choose);
  const down = rows()[2];
  expect(down?.disabled).toBe(true);
  down?.click();
  expect(choose).not.toHaveBeenCalled();
});

it('TH182 hands the start to the chosen node, and keeps this computer as it is', async () => {
  const choose = vi.fn();
  await open(READ, choose);
  rows()[0]?.click();
  expect(choose).not.toHaveBeenCalled();
  document.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]')?.click();
  flushSync();
  rows()[1]?.click();
  expect(choose).toHaveBeenCalledExactlyOnceWith('d1');
});

it('TH182 says that the other nodes are not listed when the hub does not answer', async () => {
  await open(() => Promise.resolve({ ok: false, error: { code: 'unreachable', message: 'No answer.' } }), () => undefined);
  expect(rows()).toHaveLength(1);
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('No answer.');
});
