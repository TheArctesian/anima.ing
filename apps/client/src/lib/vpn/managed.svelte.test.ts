// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import InternetExit from './InternetExit.svelte';

vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); unobserve = vi.fn(); disconnect = vi.fn(); });

const request = vi.hoisted(() => vi.fn());
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ request, address: { origin: 'https://mock.invalid' } }) }));
const shell = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: () => true }));
vi.mock('@tauri-apps/api/core', () => shell);
vi.mock('motion', async (original) => ({
  ...(await original<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const click = (label: string): void => {
  const button = [...document.querySelectorAll('button')].find((element) => (element.getAttribute('aria-label') ?? element.textContent.trim()) === label);
  if (!button) throw new Error(label);
  button.click();
  flushSync();
};

it('rechecks the exact Cloud key before asking this Hub to connect', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Macintosh');
  const slot = 'anima.vpn.last.https://mock.invalid.managed-request';
  const order = 'c'.repeat(32);
  localStorage.setItem(slot, order);
  const target = 'nodekey:' + 'a'.repeat(64);
  const other = 'nodekey:' + 'b'.repeat(64);
  const keys = [target, other, other];
  request.mockClear();
  request.mockImplementation(async (_doc, args) => ({
    ok: true, value: args.target ? { openInternetExit: 'test-offer' } : {
      linkDevices: [other, target].map(key => ({ key, name: 'Seattle', lastPresent: new Date().toISOString() })),
    },
  }));
  shell.invoke.mockClear();
  shell.invoke.mockImplementation(async (command: string) => {
    if (command === 'cloud_hub_vpn') return { version: 1, reason: 'capacity_unconfigured' };
    if (command === 'link_status') return { joined: true, state: 'up', publicKey: 'desktop' };
    if (command === 'cloud_vpn_operation') return { version: 1, request: order, state: 'ready',
      target_key: keys.shift(), remove_at: Math.floor(Date.now()/1000) + 100 };
    return { action: 'stop', value: '' };
  });
  const app = mount(InternetExit, { target: document.body });
  try {
    flushSync();
    click('Locations');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Connect to server'));
    expect(document.querySelector('details code')?.textContent).toBe('anima cloud status ' + order);
    click('Connect to server');
    await vi.waitFor(() => {
      expect(keys).toHaveLength(1);
      const join = [...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Connect to server');
      expect(join?.disabled).toBe(false);
    });
    expect(shell.invoke).not.toHaveBeenCalledWith('link_exit', expect.objectContaining({action:'connect'}));
    click('Connect to server');
    await vi.waitFor(() => expect(shell.invoke).toHaveBeenCalledWith('link_exit',
      expect.objectContaining({action:'connect', options:expect.objectContaining({target:other})})));
    expect(request).toHaveBeenCalledWith(expect.anything(), {target:other,caller:'desktop'}, 45000);
  } finally {
    await unmount(app);
    localStorage.removeItem(slot);
    vi.restoreAllMocks();
  }
});
