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
    if (args?.action === 'connect') return Promise.resolve({
      action: 'connect', value: 'Paris',
      traffic: { seconds: 65, download: 2048, upload: 512, address: '192.0.2.1' },
    });
    return Promise.resolve({ action: 'stop', value: '' });
  });
  const app = mount(InternetExit, { target: document.body });
  try {
    flushSync();
    await vi.waitFor(() => expect(document.body.textContent).toContain('Paris'));
    expect(document.body.textContent).not.toMatch(/Self|Stale/);
    expect(shell.invoke).not.toHaveBeenCalledWith('link_exit', expect.objectContaining({ action: 'connect' }));
    const search = document.querySelector<HTMLInputElement>('input[type=search]');
    if (!search) throw new Error('Search missing');
    search.value = 'unmatched';
    search.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    expect(document.body.textContent).toContain('No matching nodes');
    click('Quick Connect');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Disconnect'));
    expect(request).toHaveBeenCalledWith(expect.anything(), { target: 'peer', caller: 'test-device' }, 45000);
    expect(shell.invoke).toHaveBeenCalledWith('link_exit', { action: 'connect', value: 'synthetic-code', options: expect.objectContaining({ node: 'Paris', killSwitch: true, publicIp: false, startedBy: 'operator' }) });
    expect(document.body.textContent).not.toContain('synthetic-code');
    expect(document.body.textContent).toContain('2.0 KiB received');
    expect(document.body.textContent).toContain('00:01:05');
    expect(document.body.textContent).not.toContain('192.0.2.1');
    click('Settings');
    expect(document.querySelector('fieldset:disabled')).toBeTruthy();
    const sky = document.querySelector<HTMLInputElement>('input[name=stars]');
    if (!sky) throw new Error('Missing globe preference');
    expect(sky.closest('label')?.textContent).toContain('Starry globe background');
    expect(sky.checked).toBe(true);
    sky.click();
    flushSync();
    expect(localStorage.getItem('anima.vpn.last.https://mock.invalid.profiles')).toContain('"stars":"off"');
    click('Disconnect');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Disconnected'));
  } finally {
    await unmount(app);
    localStorage.removeItem('anima.vpn.last.https://mock.invalid.profiles');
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
      if (order.action === 'quotes') return [{ id: 'vc2-test', monthly_cost: 5 }];
      expect(order).toMatchObject({ action: 'create', ceiling: '500', invite: 'one-use', confirm: 'accept-charges', region: 'fra', plan: 'vc2-test' });
      purchased = true;
      return { id: 'vm', status: 'pending', plan: order.plan, region: order.region };
    }
    return args?.action === 'connect' ? { action: 'connect', value: label } : { action: 'stop', value: '' };
  });
  const app = mount(InternetExit, { target: document.body });
  try {
    flushSync();
    click('Orders');
    click('Manage direct orders');
    click('Browse direct rentals');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Frankfurt'));
    document.querySelector<HTMLButtonElement>('.exit-row')?.click();
    flushSync();
    await vi.waitFor(() => expect(document.querySelector('select')).toBeTruthy());
    await fill('Order name', 'frankfurt');
    await fill('Provider API key', 'synthetic');
    await fill('Compute plan', 'vc2-test');
    document.querySelector<HTMLInputElement>('input[type=checkbox]')?.click();
    flushSync();
    click('Rent and connect');
    await vi.waitFor(() => expect(purchased).toBe(true));
    await vi.waitFor(() => expect(shell.invoke).toHaveBeenCalledWith('link_exit', { action: 'connect', value: 'private', options: expect.not.objectContaining({ startedBy: 'operator' }) }), { timeout: 6500 });
    expect(document.body.textContent).not.toMatch(/one-use|private|SSH/);
  } finally {
    await unmount(app);
    vi.restoreAllMocks();
  }
}, 9000);

it('uses a preferred node and requests the next exit before switching', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Macintosh');
  const actions: string[] = [];
  const linkDevices = ['Berlin', 'London'].map((name) => ({
    name, key: name, fingerprint: name + '-id', lastPresent: new Date().toISOString(),
  }));
  request.mockImplementation(async (_doc, args) => {
    if (args.target) actions.push('request ' + String(args.target));
    return { ok: true, value: args.target ? { openInternetExit: 'test-offer' } : { linkDevices } };
  });
  shell.invoke.mockImplementation(async (command, args) => {
    if (command === 'link_status') return { joined: true, state: 'up', publicKey: 'desktop' };
    if (command === 'exit_cloud') return [];
    if (args.action !== 'status') actions.push(String(args.action));
    return args.action === 'connect' ? { action: 'connect', value: args.options.node, options: args.options } : { action: 'stop', value: '' };
  });
  const app = mount(InternetExit, { target: document.body });
  try {
    flushSync();
    await vi.waitFor(() => expect(document.body.textContent).toContain('London'));
    click('Profiles');
    const field = document.querySelector<HTMLSelectElement>('[aria-label="Quick Connect preference"]');
    if (!field) throw new Error('Missing preference');
    field.value = 'London-id';
    field.dispatchEvent(new Event('change', { bubbles: true }));
    flushSync();
    click('Quick Connect');
    await vi.waitFor(() => expect(actions).toEqual(['request London', 'connect']));
    click('Nodes');
    document.querySelector<HTMLButtonElement>('.exit-row:not(:disabled)')?.click();
    await vi.waitFor(() => expect(actions.slice(2)).toEqual(['request Berlin', 'connect']));
  } finally {
    await unmount(app);
    localStorage.removeItem('anima.vpn.last.https://mock.invalid');
    localStorage.removeItem('anima.vpn.last.https://mock.invalid.profiles');
    vi.restoreAllMocks();
  }
});

it('groups nodes by city and keeps node types in Profiles', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Linux');
  const key = 'anima.vpn.last.https://mock.invalid.profiles';
  localStorage.setItem(key, JSON.stringify({ fp1: 'fra', fp2: 'fra' }));
  const linkDevices = ['Studio', 'Home', 'exit-fra-frankfurt-1234abcd'].map((name, i) => ({
    name, key: name, fingerprint: 'fp' + (i + 1), address: 'fd::' + (i + 1), lastPresent: new Date().toISOString(),
  }));
  request.mockImplementation(async (_doc, args) => ({
    ok: true,
    value: 'after' in args ? { devices: {
      pageInfo: { hasNextPage: false }, edges: [{ node: { host: 'fd::2', kind: 'server' } }],
    } } : { linkDevices },
  }));
  shell.invoke.mockImplementation(async (command) => {
    if (command === 'link_status') return { joined: true, state: 'up', publicKey: 'desktop' };
    if (command === 'exit_cloud') return [{ id: 'fra', city: 'Frankfurt', country: 'DE' }];
    return { action: 'stop', value: '' };
  });
  const onback = vi.fn();
  const app = mount(InternetExit, { target: document.body, props: { onback } });
  try {
    flushSync();
    const panel = document.querySelector('[data-window-page]');
    expect(panel).toBeTruthy();
    expect(panel?.hasAttribute('data-hide-nav')).toBe(false);
    expect(document.querySelector('[aria-label="Show navigation"]')).toBeNull();
    const toggle = document.querySelector<HTMLButtonElement>('[aria-label="Show map"]');
    if (!toggle) throw new Error('Missing compact map toggle');
    toggle.click();
    flushSync();
    expect(document.querySelector('.exit-list')?.hasAttribute('hidden')).toBe(true);
    toggle.click();
    flushSync();
    expect(document.querySelector('.exit-list')?.hasAttribute('hidden')).toBe(false);
    click('Add node');
    await vi.waitFor(() => expect(document.body.textContent).toContain('3 nodes'));
    expect(document.body.textContent).not.toMatch(/Online|Vultr|Workstation|Local server|Cloud server/);
    click('Profiles');
    const field = document.querySelector<HTMLSelectElement>('[aria-label="Node type for Home"]');
    if (!field) throw new Error('Missing node type');
    expect(field.selectedOptions[0].textContent).toContain('Local server');
    field.value = 'Cloud server';
    field.dispatchEvent(new Event('change', { bubbles: true }));
    flushSync();
    click('Locations');
    expect(document.body.textContent).toContain('3 nodes');
    click('Profiles');
    expect(document.querySelector<HTMLSelectElement>('[aria-label="Node type for Home"]')?.value).toBe('Cloud server');
    document.querySelector<HTMLButtonElement>('[aria-label="Back to Extensions"]')?.click();
    expect(onback).toHaveBeenCalledOnce();
  } finally {
    await unmount(app);
    localStorage.removeItem(key);
    vi.restoreAllMocks();
  }
});

it('checks managed capacity without requesting a provider key or making an order', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Macintosh');
  shell.invoke.mockClear();
  shell.invoke.mockImplementation(async (command: string) => {
    if (command === 'cloud_hub_vpn') return { version: 1, reason: 'capacity_unconfigured' };
    if (command === 'link_status') return { joined: true, state: 'up', publicKey: 'desktop' };
    return { action: 'stop', value: '' };
  });
  const app = mount(InternetExit, { target: document.body });
  try {
    flushSync();
    click('Locations');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Managed VPN capacity is not configured'));
    shell.invoke.mockImplementation(async (command: string) => command === 'cloud_hub_vpn' ? {
      version: 1, reason: 'observed', expires_at: Math.floor(Date.now() / 1000) + 60, can_order: false,
      offers: [{ id: 'small', stock: 'available' }, { id: 'medium', stock: 'unknown' }],
    } : { action: 'stop', value: '' });
    click('Refresh');
    await vi.waitFor(() => expect(document.body.textContent).toContain('1 of 2 plans available'));
    expect(document.body.textContent).not.toMatch(/Vultr|Rent and connect/);
    expect(shell.invoke.mock.calls.some(([command]) => command === 'exit_cloud')).toBe(false);
  } finally {
    await unmount(app);
    vi.restoreAllMocks();
  }
});

it('requests sign-in for an expired Hub session without showing raw errors', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Linux');
  request.mockResolvedValue({ ok: false, error: { code: 'UNAUTHENTICATED', message: 'private' } });
  shell.invoke.mockImplementation(async (command: string) => command === 'link_status'
    ? { joined: true, state: 'up', publicKey: 'desktop' } : { action: 'stop', value: '' });
  const app = mount(InternetExit, { target: document.body });
  try {
    await vi.waitFor(() => expect(document.body.textContent).toContain('Sign in to this hub again'));
    expect(document.body.textContent).not.toContain('private');
  } finally {
    await unmount(app);
    vi.restoreAllMocks();
  }
});

it('U35: failed discovery and unsupported presence are distinct from an empty list and retry can recover', async () => {
  installAnimations();
  vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Linux');
  shell.invoke.mockImplementation(async (command: string) => command === 'link_status'
    ? { joined: true, state: 'up', publicKey: 'desktop' } : { action: 'stop', value: '' });
  request.mockResolvedValue({ ok: false, error: { code: 'unreachable', message: 'private' } });
  const app = mount(InternetExit, { target: document.body });
  try {
    await vi.waitFor(() => expect(document.body.textContent).toContain('Could not read the node list'));
    expect(document.body.textContent).not.toMatch(/No nodes available|private/);
    const peer = { key: 'peer', name: 'Paris', fingerprint: 'peer-id', path: 'DIRECT' };
    request.mockResolvedValue({ ok: true, value: { linkDevices: [peer] } });
    click('Retry nodes');
    await vi.waitFor(() => expect(document.body.textContent).toContain('cannot report which nodes are online'));
    expect(document.body.textContent).not.toMatch(/No nodes available|Paris/);
    request.mockResolvedValue({ ok: true, value: { linkDevices: [{ ...peer, lastPresent: new Date().toISOString() }] } });
    click('Retry nodes');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Paris'));
    expect(document.body.textContent).not.toMatch(/Retry nodes|cannot report|Could not read/);
  } finally {
    await unmount(app);
    vi.restoreAllMocks();
  }
});
