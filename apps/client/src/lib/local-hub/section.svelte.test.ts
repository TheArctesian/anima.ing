// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { LocalHubResult, LocalHubStatus } from '$lib/desktop/local-hub/shell';
import { installAnimations } from '$lib/forms/animations.fixture';
import { LocalHubWatch, type LocalHubShell } from './local-hub.svelte';
import LocalHubSection from './LocalHubSection.svelte';

const mocks = vi.hoisted(() => ({
  saveHubKey: vi.fn(), newTotp: vi.fn(), create: vi.fn(), clear: vi.fn(), navigate: vi.fn(),
}));
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ address: { origin: 'http://127.0.0.1:8443' } }) }));
vi.mock('$lib/desktop/local-hub/shell', async (importOriginal) => ({
  ...(await importOriginal<typeof import('$lib/desktop/local-hub/shell')>()),
  saveHubKey: mocks.saveHubKey, newTotp: mocks.newTotp, createLocalAccount: mocks.create,
}));
vi.mock('$lib/access/navigation', () => ({ loadClientAt: mocks.navigate }));
vi.mock('$lib/desktop/token', () => ({ clearAccessToken: mocks.clear }));

const SECTION = { id: 'settings-local-hub', title: "This computer's hub", icon: 'carbon:bare-metal-server' as const, description: 'The hub.' };
const READY: LocalHubStatus = { installed: true, running: true, state: 'ready', hub: '127.0.0.1:8443', link: { state: 'up', since: '2026-11-15T10:00:00Z' } };
const STOPPED: LocalHubStatus = { installed: true, running: false, state: 'stopped' };
let app: ReturnType<typeof mount> | undefined;

function shell(...reads: LocalHubStatus[]): LocalHubShell & { start: ReturnType<typeof vi.fn>; stop: ReturnType<typeof vi.fn>; forget: ReturnType<typeof vi.fn> } {
  const read = vi.fn<() => Promise<LocalHubResult<LocalHubStatus>>>();
  for (const status of reads) read.mockResolvedValueOnce({ ok: true, value: status });
  read.mockResolvedValue({ ok: true, value: reads.at(-1) ?? READY });
  return { read, start: vi.fn(() => Promise.resolve({ ok: true as const, value: null })), stop: vi.fn(() => Promise.resolve({ ok: true as const, value: null })), wait: () => Promise.resolve(), forget: vi.fn<(origin: string) => void>() };
}

async function settle(): Promise<void> {
  for (let round = 0; round < 4; round += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
    flushSync();
  }
}

async function open(watch: LocalHubWatch): Promise<HTMLElement> {
  const target = document.createElement('div');
  document.body.append(target);
  watch.watch();
  app = mount(LocalHubSection, { target, props: { section: SECTION, hubState: watch, mac: true } });
  await settle();
  return target;
}

function click(label: string): void {
  [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === label)?.click();
  flushSync();
}

beforeEach(() => {
  installAnimations();
  mocks.saveHubKey.mockReset();
  mocks.newTotp.mockReset();
  mocks.create.mockReset();
  mocks.clear.mockReset().mockResolvedValue(undefined);
  mocks.navigate.mockReset();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

it('FRN-006: with no hub installed the section is not shown', async () => {
  const target = await open(new LocalHubWatch(shell({ installed: false, running: false })));
  expect(target.querySelector('section')).toBeNull();
});

it('FRN-006, LHB-010, F-6: a ready hub shows its state and its link, and Stop', async () => {
  const watch = new LocalHubWatch(shell(READY));
  const target = await open(watch);
  expect(target.querySelector('h2')?.textContent).toBe("This computer's hub");
  expect(target.querySelector('.hint')?.textContent).toBe('Ready. Link up: devices can join.');
  expect(watch.origin).toBe('http://127.0.0.1:8443');
});

it('FRN-006: Stop stops the hub and shows the stopped state; Start starts it and waits until it is ready', async () => {
  const hub = shell(READY, STOPPED, { ...READY, state: 'starting' }, READY);
  const target = await open(new LocalHubWatch(hub));
  click('Stop');
  await settle();
  expect(hub.stop).toHaveBeenCalledOnce();
  expect(hub.forget).toHaveBeenCalledWith('http://127.0.0.1:8443');
  // Forgotten before the stop as well, so no request in flight during it uses the old answer (MF-1).
  expect(hub.forget.mock.invocationCallOrder[0]).toBeLessThan(hub.stop.mock.invocationCallOrder[0] ?? 0);
  expect(target.querySelector('.hint')?.textContent).toContain('Stopped.');
  hub.forget.mockClear();
  click('Start');
  await settle();
  expect(hub.start).toHaveBeenCalledOnce();
  expect(hub.forget).toHaveBeenCalledWith('http://127.0.0.1:8443');
  expect(target.querySelector('.hint')?.textContent).toContain('Ready.');
});

it('FRN-006: a hub that is still stopping offers no Start: the button says "Stopping…" and does nothing', async () => {
  const hub = shell({ installed: true, running: true, state: 'stopping' });
  const target = await open(new LocalHubWatch(hub));
  const button = [...target.querySelectorAll('button')].find((found) => found.textContent.trim() === 'Stopping…');
  expect(button?.getAttribute('aria-disabled')).toBe('true');
  button?.click();
  await settle();
  expect(hub.start).not.toHaveBeenCalled();
});

it('2.8: "Save a copy of the hub key" opens the shell dialog and says where to keep it', async () => {
  mocks.saveHubKey.mockResolvedValue({ ok: true, value: true });
  const target = await open(new LocalHubWatch(shell(READY)));
  click('Save a copy');
  await settle();
  expect(mocks.saveHubKey).toHaveBeenCalledOnce();
  expect(target.textContent).toContain('Saved. Keep it with your backups.');
});

it('FRN-007: Recover the account opens the account step of the first run', async () => {
  await open(new LocalHubWatch(shell(READY)));
  click('Recover account');
  await settle();
  const headings = [...document.querySelectorAll('[role="dialog"] h2')].map((heading) => heading.textContent);
  expect(headings).toEqual(['Recover account', 'New name and password']);
});

// Only simulated desktop responses. The real account replacement needs native confirmation.
const sample = { secret: 'JBSWY3DPEHPK3PXP', uri: 'otpauth://totp/Anima:ann?secret=JBSWY3DPEHPK3PXP&issuer=Anima' };
const password = 'sample password';
const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]');

function fill(field: HTMLInputElement | undefined, value: string) {
  if (!field) throw new Error('Missing recovery field');
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

async function beginRecovery(status: LocalHubStatus = READY) {
  await open(new LocalHubWatch(shell(status)));
  click('Recover account');
  await settle();
  const surface = dialog();
  const form = surface?.querySelector('form');
  if (!surface || !form) throw new Error('Missing recovery dialog');
  const fields = form.querySelectorAll('input');
  fill(fields[0], 'ann');
  fill(fields[1], password);
  fill(fields[2], password);
  click('Continue');
  await settle();
  expect(surface.textContent).toContain('New authenticator key');
  expect(mocks.newTotp).toHaveBeenCalledExactlyOnceWith('ann');
  return surface;
}

function digits(surface: HTMLElement) {
  const fields = [...surface.querySelectorAll<HTMLInputElement>('[aria-label="Authenticator code"] input')];
  expect(fields).toHaveLength(6);
  return fields;
}

it('FRN-007: a stopped hub keeps account recovery disabled', async () => {
  const target = await open(new LocalHubWatch(shell(STOPPED)));
  const recover = [...target.querySelectorAll('button')].find(button => button.textContent.trim() === 'Recover account');
  expect(recover?.getAttribute('aria-disabled')).toBe('true');
  recover?.click();
  await settle();
  expect(dialog()).toBeNull();
  expect(mocks.newTotp).not.toHaveBeenCalled();
});

it('FRN-007 LOG-007: retry key generation, discard the draft with Back and close only on explicit dismissal', async () => {
  mocks.newTotp.mockResolvedValueOnce({ ok: false, problem: 'busy', message: 'Key unavailable.' })
    .mockResolvedValueOnce({ ok: true, value: sample });
  const surface = await beginRecovery();
  expect(surface.querySelector('[role="alert"]')?.textContent).toBe('Key unavailable.');
  expect(surface.querySelector('[autocomplete="one-time-code"]')).toBeNull();
  click('Retry');
  await settle();
  expect(mocks.newTotp.mock.calls).toEqual([['ann'], ['ann']]);
  expect(surface.querySelector('[role="alert"]')?.textContent).toBe('');
  expect(surface.querySelector('code')?.textContent).toBe('JBSW Y3DP EHPK 3PXP');
  fill(digits(surface)[0], '42');
  click('Back');
  await settle();
  expect(surface.textContent).toContain('New name and password');
  expect(surface.querySelector('code')).toBeNull();
  expect([...surface.querySelectorAll('input')].map(field => field.value)).toEqual(['', '', '']);
  const frame = surface.parentElement;
  if (!frame) throw new Error('Missing recovery frame');
  frame.dispatchEvent(new Event('pointerdown', { bubbles: true, cancelable: true }));
  await settle();
  expect(dialog()).toBe(surface);
  surface.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  await settle();
  expect(dialog()).toBeNull();
  expect(mocks.create).not.toHaveBeenCalled();
  expect(mocks.clear).not.toHaveBeenCalled();
  expect(mocks.navigate).not.toHaveBeenCalled();
});

it('FRN-007: cancelling native confirmation restores empty code inputs and a busy retry keeps the session intact', async () => {
  mocks.newTotp.mockResolvedValue({ ok: true, value: sample });
  mocks.create.mockResolvedValueOnce({ ok: false, problem: 'cancelled' }).mockResolvedValueOnce({ ok: false, problem: 'busy' });
  const surface = await beginRecovery();
  fill(digits(surface)[0], '123456');
  await settle();
  expect(surface.querySelector('[role="alert"]')?.textContent).toBe('Recovery was cancelled. Nothing changed.');
  const retry = digits(surface);
  expect(retry.every(field => field.value === '')).toBe(true);
  expect(document.activeElement).toBe(retry[0]);
  fill(retry[0], '234567');
  await settle();
  expect(surface.querySelector('[role="alert"]')?.textContent).toBe('Wait a minute, then retry.');
  expect(mocks.create).toHaveBeenCalledTimes(2);
  expect(mocks.newTotp).toHaveBeenCalledTimes(1);
  expect(dialog()).toBe(surface);
  expect(mocks.clear).not.toHaveBeenCalled();
  expect(mocks.navigate).not.toHaveBeenCalled();
});

it('FRN-007: wait for the active local session to clear before returning to sign-in after recovery', async () => {
  mocks.newTotp.mockResolvedValue({ ok: true, value: sample });
  mocks.create.mockResolvedValue({ ok: true, value: null });
  let cleared!: () => void;
  mocks.clear.mockReturnValueOnce(new Promise<void>(resolve => { cleared = resolve; }));
  const surface = await beginRecovery();
  fill(digits(surface)[0], '123456');
  await settle();
  expect(mocks.create).toHaveBeenCalledExactlyOnceWith({ name: 'ann', password, secret: sample.secret, code: '123456' });
  expect(mocks.clear).toHaveBeenCalledExactlyOnceWith({ origin: 'http://127.0.0.1:8443' });
  expect(dialog()).toBeNull();
  expect(mocks.navigate).not.toHaveBeenCalled();
  cleared();
  await settle();
  expect(mocks.navigate).toHaveBeenCalledExactlyOnceWith('/sign-in');
});

it('FRN-007: replacing the account on a different hub leaves the current sign-in alone', async () => {
  mocks.newTotp.mockResolvedValue({ ok: true, value: sample });
  mocks.create.mockResolvedValue({ ok: true, value: null });
  const surface = await beginRecovery({ ...READY, hub: '127.0.0.1:8444' });
  fill(digits(surface)[0], '123456');
  await settle();
  expect(mocks.create).toHaveBeenCalledTimes(1);
  expect(dialog()).toBeNull();
  expect(mocks.clear).not.toHaveBeenCalled();
  expect(mocks.navigate).not.toHaveBeenCalled();
});
