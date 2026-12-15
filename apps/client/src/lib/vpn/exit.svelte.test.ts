// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import InternetExit from './InternetExit.svelte';

const request = vi.hoisted(() => vi.fn());
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ request }) }));
const shell = vi.hoisted(() => ({ invoke: vi.fn(), isTauri: () => true }));
vi.mock('@tauri-apps/api/core', () => shell);
vi.mock('motion', async (original) => ({
  ...(await original<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const click = (label: string): void => {
  const button = [...document.querySelectorAll('button')].find((element) => element.textContent.trim() === label);
  if (!button) throw new Error(label);
  button.click();
  flushSync();
};

it('offers only live peers and connects without displaying the credential', async () => {
  installAnimations();
  request.mockImplementation((_doc, args) => Promise.resolve({
    ok: true,
    value: args.target ? { openInternetExit: 'synthetic-code' } : { linkDevices: [
      { name: 'Self', key: 'test-device', lastPresent: new Date().toISOString() },
      { name: 'Paris', key: 'peer', lastPresent: new Date().toISOString() },
      { name: 'Stale', key: 'stale', lastPresent: new Date(0).toISOString() },
    ] },
  }));
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Linux');
  shell.invoke.mockImplementation((command: string, args?: { action: string }) => {
    if (command === 'link_status') return Promise.resolve({ joined: true, state: 'up', publicKey: 'test-device' });
    if (args?.action === 'connect') return Promise.resolve({ action: 'connect', value: 'Paris' });
    return Promise.resolve({ action: 'stop', value: '' });
  });
  const app = mount(InternetExit, { target: document.body });
  try {
    flushSync();
    await vi.waitFor(() => expect(document.body.textContent).toContain('Paris'));
    expect(document.body.textContent).not.toMatch(/Self|Stale/);
    expect(shell.invoke).not.toHaveBeenCalledWith('link_exit', expect.objectContaining({ action: 'connect' }));
    click('Connect');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Disconnect'));
    expect(request).toHaveBeenCalledWith(expect.anything(), { target: 'peer', caller: 'test-device' }, 45000);
    expect(shell.invoke).toHaveBeenCalledWith('link_exit', { action: 'connect', value: 'synthetic-code', node: 'Paris' });
    expect(document.body.textContent).not.toContain('synthetic-code');
    click('Disconnect');
    await vi.waitFor(() => expect(document.body.textContent).toContain('System VPN · Off'));
  } finally {
    await unmount(app);
    vi.restoreAllMocks();
  }
});

it('enrolls a rented node and connects when it reports presence', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Macintosh');
  let label = '';
  let purchased = false;
  request.mockImplementation((_doc, args) => {
    if (args.name) {
      label = args.name;
      return Promise.resolve({ ok: true, value: { createLinkInvite: { invite: 'one-use' } } });
    }
    if (args.target) return Promise.resolve({ ok: true, value: { openInternetExit: 'private' } });
    const linkDevices = [{ name: 'Self', key: 'desktop', lastPresent: new Date().toISOString() }];
    if (purchased) linkDevices.push({ name: label, key: 'rental', lastPresent: new Date().toISOString() });
    return Promise.resolve({ ok: true, value: { linkDevices } });
  });
  shell.invoke.mockImplementation(async (command: string, args?: { action: string; request: string }) => {
    if (command === 'link_status') return { joined: true, state: 'up', publicKey: 'desktop' };
    if (command === 'exit_cloud' && args) {
      const order = JSON.parse(args.request) as Record<string, string>;
      if (order.action === 'regions') return [{ id: 'fra', country: 'DE', city: 'Frankfurt' }];
      if (order.action === 'plans') return ['vc2-test'];
      expect(order).toMatchObject({ action: 'create', invite: 'one-use', confirm: 'accept-charges', region: 'fra', plan: 'vc2-test' });
      purchased = true;
      return { id: 'vm', status: 'pending', plan: order.plan, region: order.region };
    }
    return args?.action === 'connect' ? { action: 'connect', value: label } : { action: 'stop', value: '' };
  });
  const app = mount(InternetExit, { target: document.body });
  const fill = async (label: string, value: string): Promise<void> => {
    const field = await vi.waitFor(() => {
      const element = document.querySelector<HTMLInputElement | HTMLSelectElement>(`[aria-label="${label}"]`);
      if (!element) throw new Error(label);
      return element;
    });
    field.value = value;
    field.dispatchEvent(new Event(field.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true }));
    flushSync();
  };
  try {
    flushSync();
    await fill('Order name', 'frankfurt');
    await fill('Vultr API key', 'synthetic');
    click('Find locations');
    await fill('Country and city', 'fra');
    await fill('Compute plan', 'vc2-test');
    document.querySelector<HTMLInputElement>('input[type=checkbox]')?.click();
    flushSync();
    click('Rent and connect');
    await vi.waitFor(() => expect(purchased).toBe(true));
    await vi.waitFor(() => expect(shell.invoke).toHaveBeenCalledWith('link_exit', { action: 'connect', value: 'private', node: label }), { timeout: 6500 });
    expect(document.body.textContent).not.toMatch(/one-use|private|SSH/);
  } finally {
    await unmount(app);
    vi.restoreAllMocks();
  }
}, 9000);
