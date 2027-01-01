// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Account, CloudApi, Options, Ordered, Plan } from '../api';
import ServerOrder from '../ServerOrder.svelte';

const WORK: Account = { id: 'a1', label: 'Work', state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: 10, monthlyCost: 0, unpricedServers: 0, provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false } };
const HOME: Account = { ...WORK, id: 'a2', label: 'Home', provider: { key: 'proxmox', name: 'Proxmox VE', sizedByHand: true } };
const OPTIONS: Options = {
  currency: 'EUR',
  locations: [{ id: 'fsn1', name: 'Falkenstein' }],
  types: [{ id: 'cx23', name: 'CX23', cores: 2, memoryMb: 4096, diskGb: 40, prices: [{ location: 'fsn1', hourly: 0.0066, monthly: 4 }] }],
  images: [{ id: 'ubuntu', name: 'Ubuntu 24.04', location: null }],
  sshKeys: [],
};
const PLAN: Plan = { order: 'o1', names: ['web-1', 'web-2'], monthlyEach: 4, monthly: 8, refusal: null, account: { currency: 'EUR', monthlyLimit: null } };
type Line = Ordered['lines'][number];
const made = (name: string): Line => ({ name, state: 'ORDERED', fault: null, server: { id: name, state: 'JOINED', fault: null, takesInstall: false, device: { id: `d-${name}` } } });
const refused = (name: string): Line => ({ name, state: 'REFUSED', fault: 'Hetzner Cloud says: the place is full.', server: null });

const ok = <T>(value: T) => Promise.resolve({ ok: true as const, value });
let app: ReturnType<typeof mount> | undefined;

function fakeApi(plan: Plan = PLAN) {
  return {
    options: vi.fn<CloudApi['options']>(() => ok(OPTIONS)),
    create: vi.fn<CloudApi['create']>(() => ok('s1')),
    plan: vi.fn<CloudApi['plan']>((asked) => ok(asked.count === 1 ? { ...plan, names: ['server'] } : plan)),
    createSeveral: vi.fn<CloudApi['createSeveral']>(() => ok('o1')),
    ordered: vi.fn<CloudApi['ordered']>(() => ok({ id: 'o1', lines: [made('web-1'), made('web-2')] })),
    retry: vi.fn<CloudApi['retry']>(() => ok('o1')),
    limit: vi.fn<CloudApi['limit']>(() => ok('a1')),
  };
}

/** The plans that a person asked for; the form asks one more for a free name. */
const totals = (api: ReturnType<typeof fakeApi>) => api.plan.mock.calls.filter(([asked]) => asked.count > 1).length;

async function settle(): Promise<void> {
  for (let turn = 0; turn < 3; turn += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
    flushSync();
  }
}

async function open(api: ReturnType<typeof fakeApi>, accounts: readonly Account[] = [WORK]): Promise<HTMLElement> {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(ServerOrder, { target, props: { api, accounts, onlimited: vi.fn(), pollMs: 100_000, ondone: vi.fn(), oncancel: vi.fn() } });
  await settle();
  return target;
}

function button(target: HTMLElement, text: string): HTMLButtonElement | undefined {
  return [...target.querySelectorAll('button')].find((one) => one.textContent.trim() === text);
}

async function press(target: HTMLElement, text: string): Promise<void> {
  const found = button(target, text);
  if (found === undefined) throw new Error(`no button ${text}: ${target.textContent}`);
  found.click();
  await settle();
}

function fill(target: HTMLElement, label: string, value: string): void {
  const name = [...target.querySelectorAll('label')].find((one) => one.textContent.trim().startsWith(label));
  const field = name === undefined ? target.querySelector(`input[aria-label="${label}"]`) : document.getElementById(name.htmlFor);
  if (!(field instanceof HTMLInputElement)) throw new Error(`no field ${label}: ${target.textContent}`);
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

async function planned(target: HTMLElement): Promise<void> {
  fill(target, 'How many', '2');
  fill(target, 'Name', 'web');
  await press(target, 'See the total');
}

afterEach(() => {
  localStorage.clear();
  if (app !== undefined) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

describe('several servers in one order (CVM-034)', () => {
  it('shows each name, the price of each and the exact total before it orders, and sends what was confirmed', async () => {
    const api = fakeApi();
    const target = await open(api);
    await planned(target);
    expect(api.plan).toHaveBeenLastCalledWith({ account: 'a1', name: 'web', count: 2, location: 'fsn1', type: 'cx23' });
    for (const words of ['web-1', 'web-2', 'EUR 4.00', 'EUR 8.00']) expect(target.textContent).toContain(words);
    expect(api.createSeveral).not.toHaveBeenCalled();
    await press(target, 'Make 2 servers for EUR 8.00 a month');
    expect(api.createSeveral).toHaveBeenCalledExactlyOnceWith({
      account: 'a1', order: 'o1', names: ['web-1', 'web-2'], monthly: 8, location: 'fsn1', image: 'ubuntu', type: 'cx23', sshKeys: [], end: { deleteAfterHours: null, idleMinutes: null },
    });
    expect(api.create).not.toHaveBeenCalled();
    expect(target.textContent).toContain('In Devices');
  });

  it('does not plan a number that is not from 1 to 10, and one server needs no second screen', async () => {
    const api = fakeApi();
    const target = await open(api);
    fill(target, 'Name', 'web');
    fill(target, 'How many', '11');
    await press(target, 'See the total');
    expect(totals(api)).toBe(0);
    expect(target.textContent).toContain('from 1 to 10');
    fill(target, 'How many', '1');
    await press(target, 'Make server');
    expect(api.create).toHaveBeenCalledOnce();
  });

  it('orders nothing past a limit and gives the reason', async () => {
    const target = await open(fakeApi({ ...PLAN, refusal: 'The limit is EUR 5.00 a month.' }));
    await planned(target);
    expect(target.textContent).toContain('The limit is EUR 5.00 a month.');
    expect([...target.querySelectorAll('button')].map((one) => one.textContent.trim() || one.getAttribute('aria-label'))).toEqual(['Back']);
  });

  it('offers a limit when there is none, and plans again with it', async () => {
    const api = fakeApi();
    const target = await open(api);
    await planned(target);
    await press(target, 'Set a limit');
    fill(target, 'Most a month (EUR)', '5');
    await press(target, 'Save limits');
    expect(api.limit).toHaveBeenCalledWith('a1', { monthly: 5, servers: 10 });
    expect(totals(api)).toBe(2);
  });

  it('says that the provider gives no price, and that own hardware costs nothing at a provider', async () => {
    const target = await open(fakeApi({ ...PLAN, monthlyEach: null, monthly: null }));
    await planned(target);
    expect(target.textContent).toContain('does not say the price here');
    expect(button(target, 'Make 2 servers')).toBeDefined();
    if (app !== undefined) void unmount(app);
    const home = await open(fakeApi({ ...PLAN, monthlyEach: 0, monthly: 0 }), [HOME]);
    await planned(home);
    expect(home.textContent).toContain('your own hardware');
    expect(button(home, 'Make 2 servers')).toBeDefined();
  });
});

describe('an order that did not end well (CVM-034)', () => {
  it('sends the same order again when the hub gave no answer', async () => {
    const api = fakeApi();
    api.createSeveral.mockResolvedValueOnce({ ok: false, error: { code: 'INTERNAL', message: 'The hub did not answer.' } });
    const target = await open(api);
    await planned(target);
    await press(target, 'Make 2 servers for EUR 8.00 a month');
    expect(target.textContent).toContain('The hub did not answer.');
    await press(target, 'Make 2 servers for EUR 8.00 a month');
    expect(api.createSeveral.mock.calls[1]).toEqual(api.createSeveral.mock.calls[0]);
    expect(totals(api)).toBe(1);
  });

  it('shows which servers were made and which were not, and tries only the order again', async () => {
    const api = fakeApi();
    api.ordered.mockResolvedValueOnce({ ok: true, value: { id: 'o1', lines: [made('web-1'), refused('web-2')] } });
    const target = await open(api);
    await planned(target);
    await press(target, 'Make 2 servers for EUR 8.00 a month');
    expect(target.textContent).toContain('Not made: Hetzner Cloud says: the place is full.');
    expect(target.textContent).toContain('1 of 2 servers were not made and cost nothing');
    await press(target, 'Try again');
    expect(api.retry).toHaveBeenCalledExactlyOnceWith('o1');
    expect(api.createSeveral).toHaveBeenCalledOnce();
    expect(button(target, 'Try again')).toBeUndefined();
  });
});

describe('one server with the values that are filled in (CVM-035)', () => {
  const ordered = { account: 'a1', name: 'server', location: 'fsn1', image: 'ubuntu', type: 'cx23', sshKeys: [], end: { deleteAfterHours: null, idleMinutes: null } };

  it('labels a fixed location and system without offering redundant choices', async () => {
    const api = fakeApi();
    const target = await open(api);
    const details = [...target.querySelectorAll('dl dt')].map(term => [term.textContent, term.nextElementSibling?.textContent]);
    expect(details).toContainEqual(['Location', 'Falkenstein']);
    expect(details).toContainEqual(['System', 'Ubuntu 24.04']);
    expect(target.querySelector('[role="radiogroup"][aria-label="Location"], [role="radiogroup"][aria-label="System"]')).toBeNull();
    await press(target, 'Make server');
    expect(api.create).toHaveBeenCalledExactlyOnceWith(ordered);
  });

  it('orders with one press, and starts the next order with the last choices but never with an automatic delete', async () => {
    const api = fakeApi();
    api.options.mockImplementation(() => ok({ ...OPTIONS, types: [...OPTIONS.types, { id: 'big', name: 'big', cores: 8, memoryMb: 16_384, diskGb: 80, prices: [{ location: 'fsn1', hourly: 0.1, monthly: 60 }] }] }));
    const target = await open(api);
    expect(target.textContent, 'the price is on the screen before the press').toContain('EUR 4.00 a month');
    await press(target, 'Make server');
    expect(api.create).toHaveBeenLastCalledWith(ordered);
    target.querySelector<HTMLInputElement>('input[type="radio"][value="big"]')?.click();
    await press(target, 'Automatic delete: Never');
    target.querySelector<HTMLInputElement>('input[type="radio"][value="after-24"]')?.click();
    flushSync();
    await press(target, 'Make server');
    expect(api.create).toHaveBeenLastCalledWith({ ...ordered, type: 'big', end: { deleteAfterHours: 24, idleMinutes: null } });
    if (app !== undefined) void unmount(app);
    await press(await open(api), 'Make server');
    expect(api.create).toHaveBeenLastCalledWith({ ...ordered, type: 'big' });
  });

  it('sends a size by hand for a provider that has no types', async () => {
    const api = fakeApi();
    const target = await open(api, [HOME]);
    fill(target, 'Name', 'lab');
    await press(target, 'Exact size');
    fill(target, 'CPU cores', '4');
    await press(target, 'Make server');
    expect(api.create).toHaveBeenCalledWith({ account: 'a2', name: 'lab', location: 'fsn1', image: 'ubuntu', size: { cores: 4, memoryMb: 2048, diskGb: 20 }, sshKeys: [], end: ordered.end });
  });

  it('keeps the name that the person typed when the free name comes later', async () => {
    const api = fakeApi();
    const later = Promise.withResolvers<Awaited<ReturnType<CloudApi['plan']>>>();
    api.plan.mockReturnValueOnce(later.promise);
    const target = await open(api);
    fill(target, 'Name', 'mail');
    later.resolve({ ok: true, value: { ...PLAN, names: ['server-1'] } });
    await settle();
    await press(target, 'Make server');
    expect(api.create).toHaveBeenLastCalledWith({ ...ordered, name: 'mail' });
  });
});
