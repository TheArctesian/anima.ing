// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Account, CloudApi, Options, Provider, Server } from './api';
import { imagesIn, nameProblem, priceOf, sizesIn } from './offer';
import OwnCloud from './OwnCloud.svelte';

const HETZNER: Account = { id: 'a1', label: 'Work', state: 'CONNECTED', fault: null, provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false } };
const HOME: Account = { id: 'a2', label: 'Home', state: 'CONNECTED', fault: null, provider: { key: 'proxmox', name: 'Proxmox VE', sizedByHand: true } };
const WEB: Server = { id: 's1', name: 'web-1', location: 'fsn1', type: 'cx23', state: 'JOINED', fault: null, device: { id: 'd1' }, account: { id: 'a1', label: 'Work', provider: { name: 'Hetzner Cloud' } } };
const PROVIDERS: Provider[] = [{
  key: 'hetzner', name: 'Hetzner Cloud',
  fields: [{ key: 'token', label: 'API token', secret: true, required: true, help: 'A Read & Write token.', link: 'https://console.hetzner.com/', choices: [] }],
}];
const SIZE = { cores: 2, memoryMb: 4096, diskGb: 40 };
const OPTIONS: Options = {
  currency: 'EUR',
  locations: [{ id: 'fsn1', name: 'Falkenstein' }, { id: 'ash', name: 'Ashburn' }],
  types: [
    { ...SIZE, id: 'big', name: 'big', prices: [{ location: 'fsn1', hourly: 0.1, monthly: 60 }] },
    { ...SIZE, id: 'cx23', name: 'CX23', prices: [{ location: 'fsn1', hourly: 0.0066, monthly: 4 }, { location: 'ash', hourly: null, monthly: null }] },
  ],
  images: [{ id: 'ubuntu', name: 'Ubuntu 24.04', location: null }, { id: 'debian', name: 'Debian 13', location: 'ash' }],
  sshKeys: [],
};

let app: ReturnType<typeof mount> | undefined;
const changed = vi.fn();
const ok = <T>(value: T) => Promise.resolve({ ok: true as const, value });

function fakeApi(accounts: readonly Account[], servers: (readonly Server[])[]) {
  const api = {
    providers: vi.fn<CloudApi['providers']>(() => ok(PROVIDERS)),
    accounts: vi.fn<CloudApi['accounts']>(() => ok(accounts)),
    options: vi.fn<CloudApi['options']>(() => ok(OPTIONS)),
    servers: vi.fn<CloudApi['servers']>(() => ok(servers.at(-1) ?? [])),
    connect: vi.fn<CloudApi['connect']>(() => ok('a1')),
    disconnect: vi.fn<CloudApi['disconnect']>(() => ok('a1')),
    create: vi.fn<CloudApi['create']>(() => ok('s1')),
    delete: vi.fn<CloudApi['delete']>(() => ok('s1')),
  };
  for (const list of servers) api.servers.mockResolvedValueOnce({ ok: true, value: list });
  return api;
}

async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

async function open(api: CloudApi): Promise<HTMLElement> {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(OwnCloud, { target, props: { api, onchanged: changed, pollMs: 10 } });
  await settle();
  return target;
}

async function press(target: HTMLElement, text: string): Promise<void> {
  const found = [...target.querySelectorAll('button')].find((one) => one.textContent.trim() === text);
  if (found === undefined) throw new Error(`no button ${text}: ${target.textContent}`);
  found.click();
  flushSync();
  await settle();
}

function control(target: HTMLElement, label: string): HTMLInputElement | HTMLSelectElement {
  const name = [...target.querySelectorAll('label')].find((one) => one.textContent.trim().startsWith(label));
  const found = name === undefined ? null : document.getElementById(name.htmlFor);
  if (found instanceof HTMLInputElement || found instanceof HTMLSelectElement) return found;
  throw new Error(`no field ${label}: ${target.textContent}`);
}

function fill(target: HTMLElement, label: string, value: string): void {
  const field = control(target, label);
  field.value = value;
  field.dispatchEvent(new Event(field instanceof HTMLSelectElement ? 'change' : 'input', { bubbles: true }));
  flushSync();
}

afterEach(() => {
  vi.useRealTimers();
  if (app !== undefined) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
  changed.mockReset();
});

describe('servers in the person’s own cloud (CVM-030)', () => {
  it('connects an account with the form of its provider, and the token is a password field', async () => {
    const api = fakeApi([], [[]]);
    const target = await open(api);
    await press(target, 'Connect account');
    expect(control(target, 'API token').type).toBe('password');
    await press(target, 'Connect');
    expect(api.connect, 'a required value is missing').not.toHaveBeenCalled();
    fill(target, 'API token', ' fake-token ');
    await press(target, 'Connect');
    expect(api.connect).toHaveBeenCalledWith({ provider: 'hetzner', label: '', credentials: [{ key: 'token', value: 'fake-token' }], replaces: null });
  });

  it('orders the shown size, place and system once, with the price of the place on the screen', async () => {
    const api = fakeApi([HETZNER], [[]]);
    const target = await open(api);
    await press(target, 'New server');
    expect(target.textContent).toContain('EUR 4.00 a month');
    fill(target, 'Name', 'Web 1');
    await press(target, 'Make server');
    expect(api.create, 'not a host name').not.toHaveBeenCalled();
    fill(target, 'Name', 'web-1');
    fill(target, 'Location', 'ash');
    expect(target.textContent).toContain('does not say the price');
    fill(target, 'System', 'debian');
    await press(target, 'Make server');
    expect(api.create).toHaveBeenCalledOnce();
    expect(api.create).toHaveBeenCalledWith({ account: 'a1', name: 'web-1', location: 'ash', image: 'debian', type: 'cx23', sshKeys: [] });
  });

  it('sends a size by hand for a provider that has no types', async () => {
    const api = fakeApi([HOME], [[]]);
    const target = await open(api);
    await press(target, 'New server');
    fill(target, 'Name', 'lab');
    fill(target, 'CPU cores', '4');
    await press(target, 'Make server');
    expect(api.create).toHaveBeenCalledWith({ account: 'a2', name: 'lab', location: 'fsn1', image: 'ubuntu', size: { cores: 4, memoryMb: 2048, diskGb: 20 }, sshKeys: [] });
  });

});

describe('the servers in the list (CVM-030)', () => {
  it('follows a new server until it is a device, and then refreshes Devices one time', async () => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
    const api = fakeApi([HETZNER], [[{ ...WEB, state: 'CREATING', device: null }], [{ ...WEB, state: 'JOINING', device: null }], [WEB]]);
    const target = await open(api);
    expect(target.textContent).toContain('The provider is making it');
    vi.advanceTimersByTime(10);
    await settle();
    expect(target.textContent).toContain('Installing Anima');
    vi.advanceTimersByTime(10);
    await settle();
    expect(target.textContent).toContain('In Devices');
    expect(changed).toHaveBeenCalledOnce();
    vi.advanceTimersByTime(50);
    await settle();
    expect(api.servers, 'it stops to ask').toHaveBeenCalledTimes(3);
  });

  it('deletes only after the exact name', async () => {
    const api = fakeApi([HETZNER], [[WEB]]);
    const target = await open(api);
    await press(target, 'Delete');
    fill(target, 'Type web-1', 'web');
    await press(target, 'Delete server');
    expect(api.delete).not.toHaveBeenCalled();
    fill(target, 'Type web-1', 'web-1');
    await press(target, 'Delete server');
    expect(api.delete).toHaveBeenCalledWith('s1', 'web-1');
    expect(changed).toHaveBeenCalledOnce();
  });

  it('keeps the server and says why when the provider refuses the delete', async () => {
    const api = fakeApi([HETZNER], [[WEB]]);
    api.delete.mockResolvedValue({ ok: false, error: { code: 'VALIDATION', message: 'Hetzner says: protected', fields: [] } });
    const target = await open(api);
    await press(target, 'Delete');
    fill(target, 'Type web-1', 'web-1');
    await press(target, 'Delete server');
    expect(target.textContent).toContain('Hetzner says: protected');
    expect(changed).not.toHaveBeenCalled();
  });

  it('shows the cheapest type first, only the images of the place, and the name rule of the hub', () => {
    expect(sizesIn(OPTIONS, 'fsn1').map((size) => size.id)).toEqual(['cx23', 'big']);
    expect(sizesIn(OPTIONS, 'ash').map((size) => priceOf(size, 'EUR'))).toEqual([null]);
    expect(imagesIn(OPTIONS, 'fsn1').map((image) => image.id)).toEqual(['ubuntu']);
    for (const name of ['web-1', 'a', '7']) expect(nameProblem(name)).toBeNull();
    for (const name of ['', '-a', 'a-', 'A', 'a.b', 'a'.repeat(64)]) expect(nameProblem(name)).not.toBeNull();
  });
});
