// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Account, CloudApi, FoundServer, Install, Options, Provider, Server } from './api';
import OwnCloud from './OwnCloud.svelte';
import { OwnCloudState } from './own-cloud.svelte';

const LIMITS = { currency: 'EUR', monthlyLimit: 20, mostServers: 10, monthlyCost: 4, unpricedServers: 0 };
const KEPT = { deleteAfterHours: null, idleMinutes: null };
const HETZNER: Account = { id: 'a1', label: 'Work', state: 'CONNECTED', fault: null, ...LIMITS, provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false } };
const HOME: Account = { id: 'a2', label: 'Home', state: 'CONNECTED', fault: null, ...LIMITS, provider: { key: 'proxmox', name: 'Proxmox VE', sizedByHand: true } };
const WEB: Server = { id: 's1', name: 'web-1', providerId: '40', imported: false, location: 'fsn1', type: 'cx23', state: 'JOINED', fault: null, takesInstall: false, deleteAt: null, idleMinutes: null, endFault: null, device: { id: 'd1' }, account: { id: 'a1', label: 'Work', provider: { name: 'Hetzner Cloud' } } };
const AT_HETZNER: Provider = {
  key: 'hetzner', name: 'Hetzner Cloud',
  fields: [{ key: 'token', label: 'API token', secret: true, file: false, required: true, pasted: true, help: 'A Read & Write token.', link: 'https://console.hetzner.com/', choices: [] }],
};
const OLD: FoundServer = { id: '7', name: 'Web 1', suggestedName: 'web-1', location: 'fsn1', type: 'cx23', state: 'RUNNING', device: null };
const INSTALL: Install = { line: `(cd / && ${'x'.repeat(200)})`, code: 'anima-install.1.secret', expiresAt: '2026-12-23T09:15:00Z' };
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
    providers: vi.fn<CloudApi['providers']>(() => ok([AT_HETZNER])),
    accounts: vi.fn<CloudApi['accounts']>(() => ok(accounts)),
    options: vi.fn<CloudApi['options']>(() => ok(OPTIONS)),
    servers: vi.fn<CloudApi['servers']>(() => ok(servers.at(-1) ?? [])),
    found: vi.fn<CloudApi['found']>(() => ok([OLD])),
    import: vi.fn<CloudApi['import']>(() => ok(INSTALL)),
    forget: vi.fn<CloudApi['forget']>(() => ok('s1')),
    connect: vi.fn<CloudApi['connect']>(() => ok('a1')),
    disconnect: vi.fn<CloudApi['disconnect']>(() => ok('a1')),
    limit: vi.fn<CloudApi['limit']>(() => ok('a1')),
    end: vi.fn<CloudApi['end']>(() => ok('s1')),
    create: vi.fn<CloudApi['create']>(() => ok('s1')),
    delete: vi.fn<CloudApi['delete']>(() => ok('s1')),
    plan: vi.fn<CloudApi['plan']>(() => ok({ order: 'o1', names: ['server-2'], monthlyEach: 4, monthly: 4, refusal: null, account: { currency: 'EUR', monthlyLimit: null } })),
    createSeveral: vi.fn<CloudApi['createSeveral']>(),
    ordered: vi.fn<CloudApi['ordered']>(),
    retry: vi.fn<CloudApi['retry']>(),
  };
  for (const list of servers) api.servers.mockResolvedValueOnce({ ok: true, value: list });
  return api;
}

async function settle(): Promise<void> {
  for (let turn = 0; turn < 2; turn += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
    flushSync();
  }
}

async function open(api: CloudApi, props: { provider?: Provider; startWith?: string } = {}): Promise<HTMLElement> {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(OwnCloud, { target, props: { cloud: new OwnCloudState(api), ...props, onchanged: changed, pollMs: 10 } });
  await settle();
  return target;
}

async function press(target: HTMLElement, text: string): Promise<void> {
  const found = [...target.querySelectorAll('button')].find((one) => one.textContent.trim() === text);
  if (found === undefined) throw new Error(`no button ${text}: ${target.textContent}`);
  found.click();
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
  localStorage.clear();
  vi.useRealTimers();
  if (app !== undefined) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
  changed.mockReset();
});

describe('servers in the person’s own cloud (CVM-030)', () => {
  it('connects an account with the form of its provider, and the token is a password field', async () => {
    const api = fakeApi([], [[]]);
    const target = await open(api, { provider: AT_HETZNER });
    expect(control(target, 'API token').type).toBe('password');
    expect(api.providers, 'the page has the fields already').not.toHaveBeenCalled();
    await press(target, 'Connect');
    expect(api.connect, 'a required value is missing').not.toHaveBeenCalled();
    fill(target, 'API token', ' fake-token ');
    await press(target, 'Connect');
    expect(api.connect).toHaveBeenCalledWith({ provider: 'hetzner', label: '', credentials: [{ key: 'token', value: 'fake-token' }], replaces: null });
  });

  it('says what the person can do before an account is connected, and opens the first server right after it (CVM-035)', async () => {
    const api = fakeApi([], [[]]);
    const target = await open(api, { provider: AT_HETZNER });
    expect(target.textContent).toContain('up to 10 at once');
    api.accounts.mockResolvedValue({ ok: true, value: [HOME, HETZNER] });
    fill(target, 'API token', 'fake-token');
    await press(target, 'Connect');
    await settle();
    expect(api.options, 'the new account is chosen').toHaveBeenCalledExactlyOnceWith('a1');
    expect(target.textContent).toContain('Make server');
  });

  it('orders the shown size, place and system once, with the price of the place on the screen', async () => {
    const api = fakeApi([HETZNER], [[]]);
    const target = await open(api, { startWith: 'a1' });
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
    expect(api.create).toHaveBeenCalledWith({ account: 'a1', name: 'web-1', location: 'ash', image: 'debian', type: 'cx23', sshKeys: [], end: KEPT });
  });

  it('sends a size by hand for a provider that has no types', async () => {
    const api = fakeApi([HOME], [[]]);
    const target = await open(api);
    await press(target, 'New server');
    fill(target, 'Name', 'lab');
    fill(target, 'CPU cores', '4');
    await press(target, 'Make server');
    expect(api.create).toHaveBeenCalledWith({ account: 'a2', name: 'lab', location: 'fsn1', image: 'ubuntu', size: { cores: 4, memoryMb: 2048, diskGb: 20 }, sshKeys: [], end: KEPT });
  });
});

describe('limits and automatic delete (CVM-031, CVM-032)', () => {
  it('shows what the account costs, and an empty field is no limit', async () => {
    const api = fakeApi([HETZNER], [[]]);
    const target = await open(api, { provider: AT_HETZNER });
    expect(target.textContent).toContain('EUR 4.00 of 20.00 a month, at most 10 servers');
    await press(target, 'Limits');
    fill(target, 'Most a month (EUR)', '');
    fill(target, 'Most servers', '3');
    await press(target, 'Save limits');
    expect(api.limit).toHaveBeenCalledWith('a1', { monthly: null, servers: 3 });
  });

  it('does not save a text that is not a number as no limit', async () => {
    const api = fakeApi([HETZNER], [[]]);
    const target = await open(api, { provider: AT_HETZNER });
    await press(target, 'Limits');
    const field = control(target, 'Most a month (EUR)');
    // A browser gives `20..5` as an empty value with bad input; jsdom does not.
    fill(target, 'Most a month (EUR)', '');
    Object.defineProperty(field, 'validity', { configurable: true, value: { badInput: true } });
    await press(target, 'Save limits');
    expect(api.limit).not.toHaveBeenCalled();
    expect(target.textContent).toContain('Give a number');
    Object.defineProperty(field, 'validity', { value: { badInput: false } });
    await press(target, 'Save limits');
    expect(api.limit).toHaveBeenCalledWith('a1', { monthly: null, servers: 10 });
  });

  it('says how many servers the cost leaves out', async () => {
    const target = await open(fakeApi([{ ...HETZNER, monthlyLimit: null, monthlyCost: 0, unpricedServers: 2 }], [[]]), { provider: AT_HETZNER });
    expect(target.textContent).toContain('EUR 0.00 a month, no monthly limit, without 2 servers of unknown price');
  });

  it('orders a server with an end, and says that nobody is asked again', async () => {
    const api = fakeApi([HETZNER], [[]]);
    const target = await open(api);
    await press(target, 'New server');
    expect(target.textContent).not.toContain('without asking again');
    fill(target, 'Delete it automatically', 'after-24');
    expect(target.textContent).toContain('without asking again');
    fill(target, 'Name', 'web-1');
    await press(target, 'Make server');
    expect(api.create.mock.calls[0]?.[0].end).toEqual({ deleteAfterHours: 24, idleMinutes: null });
  });

  it('changes the end of a server and shows why it is still there', async () => {
    const api = fakeApi([HETZNER], [[{ ...WEB, idleMinutes: 90, endFault: 'Hetzner says: protected' }]]);
    const target = await open(api);
    expect(target.textContent).toContain('when idle for 90 minutes');
    expect(target.textContent).toContain('tries again: Hetzner says: protected');
    await press(target, 'Automatic delete');
    fill(target, 'Delete it automatically', 'idle-8');
    expect(target.textContent).toContain('waits for visitors');
    await press(target, 'Save');
    expect(api.end).toHaveBeenCalledWith('s1', { deleteAfterHours: null, idleMinutes: 480 });
  });
});

describe('the import of a server that is there already (CVM-033)', () => {
  it('imports with the suggested name and shows the code only when asked', async () => {
    const api = fakeApi([HETZNER], [[]]);
    const target = await open(api);
    await press(target, 'Import server');
    expect(api.found).toHaveBeenCalledWith('a1');
    await press(target, 'Import');
    fill(target, 'Name in Anima', 'Web 1');
    await press(target, 'Import server');
    expect(api.import, 'not a host name').not.toHaveBeenCalled();
    fill(target, 'Name in Anima', 'web-1');
    await press(target, 'Import server');
    expect(api.import).toHaveBeenCalledWith({ account: 'a1', server: '7', name: 'web-1' });
    expect(target.textContent).not.toContain('secret');
    await press(target, 'Show code');
    expect(target.textContent).toContain('anima-install.1.secret');
    await press(target, 'Done');
    expect(api.servers).toHaveBeenCalledTimes(2);
  });

  it('installs nothing on a server that is a device already', async () => {
    const api = fakeApi([HETZNER], [[]]);
    api.found.mockResolvedValue({ ok: true, value: [{ ...OLD, device: { id: 'd1', name: 'old-web' } }] });
    api.import.mockResolvedValue({ ok: true, value: null });
    const target = await open(api);
    await press(target, 'Import server');
    expect(target.textContent).toContain('In Devices as old-web');
    await press(target, 'Import');
    expect(target.textContent).toContain('nothing is installed');
    await press(target, 'Import server');
    expect(target.textContent).toContain('New server');
  });

  it('gives a new command for a server that waits, and removes it from the list only', async () => {
    const waits: Server = { ...WEB, imported: true, state: 'FAILED', fault: 'Get a new install command', takesInstall: true, device: null };
    const api = fakeApi([HETZNER], [[waits]]);
    const target = await open(api);
    await press(target, 'Install command');
    expect(api.import).toHaveBeenCalledWith({ account: 'a1', server: '40', name: null });
    expect(target.textContent).toContain('Install code');
    await press(target, 'Done');
    await press(target, 'Remove from list');
    expect(api.forget).toHaveBeenCalledWith('s1');
    expect(api.delete).not.toHaveBeenCalled();
    expect(changed).not.toHaveBeenCalled();
  });
});

describe('a new install command for a server in the list (CVM-030, CVM-033)', () => {
  it('shows a server that became a device by another way, with no install command', async () => {
    const waits: Server = { ...WEB, imported: true, state: 'FAILED', fault: 'Get a new install command', takesInstall: true, device: null };
    const api = fakeApi([HETZNER], [[waits], [{ ...WEB, imported: true }]]);
    api.import.mockResolvedValue({ ok: true, value: null });
    const target = await open(api);
    await press(target, 'Install command');
    expect(target.textContent).toContain('In Devices');
    expect(target.textContent).not.toContain('Install code');
    expect(changed).toHaveBeenCalledOnce();
  });

  it('gives an install command for a server of Anima only when the hub says so', async () => {
    const failed: Server = { ...WEB, state: 'FAILED', fault: 'It did not join', takesInstall: true, device: null };
    const installs: Server = { ...WEB, id: 's2', name: 'web-2', providerId: '41', state: 'JOINING', device: null };
    const api = fakeApi([HETZNER], [[installs, failed]]);
    const target = await open(api);
    expect(target.querySelector('[aria-label="Install command for web-2"]')).toBeNull();
    expect(target.textContent).not.toContain('Remove from list');
    await press(target, 'Install command');
    expect(api.import).toHaveBeenCalledWith({ account: 'a1', server: '40', name: null });
    expect(target.textContent).toContain('Install code');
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
});
