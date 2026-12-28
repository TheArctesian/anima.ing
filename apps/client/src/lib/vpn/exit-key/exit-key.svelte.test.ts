// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import ConnectAccount from '$lib/devices/own-cloud/accounts/ConnectAccount.svelte';
import { ExitKey } from './exit-key.svelte';
import { update } from '../runtime/rentals';
import ExitKeyPart from './ExitKeyPart.svelte';

const mocks = vi.hoisted(() => ({ cloud: vi.fn() }));
vi.mock('$lib/desktop/link/exit', () => ({ cloud: mocks.cloud }));
vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const HUB = 'https://hub.example';
const showScreen = useScreen();
const settled = async () => {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
};
const button = (name: string) => [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === name) ?? expect.fail(`no ${name}`);

function type(value: string): HTMLInputElement {
  const input = document.querySelector<HTMLInputElement>('input[type="password"]') ?? expect.fail('no field');
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  return input;
}

beforeEach(() => {
  localStorage.clear();
  mocks.cloud.mockReset().mockResolvedValue(true);
});

it('ITG-015: the key goes to the keychain only, and can be forgotten', async () => {
  const exitKey = new ExitKey(HUB);
  showScreen(ExitKeyPart, { exitKey });
  type('fake-key');
  button('Save on this computer').click();
  await settled();
  expect(mocks.cloud).toHaveBeenCalledExactlyOnceWith({ action: 'save-key', token: 'fake-key', vault: HUB });
  expect(JSON.stringify({ ...localStorage })).not.toContain('fake-key');
  expect(new ExitKey(HUB).saved).toBe(true);
  button('Forget the key').click();
  await settled();
  expect(mocks.cloud).toHaveBeenLastCalledWith({ action: 'forget-key', vault: HUB });
  expect(new ExitKey(HUB).saved).toBe(false);
});

it('ITG-015: a key that an order needs for its deletion stays', async () => {
  const exitKey = new ExitKey(HUB);
  await exitKey.save('fake-key');
  update(HUB, 'o1', { id: 'o1', name: 'a', label: 'a', start: 0, monthly: 5, expiry: 1, onDisconnect: false });
  expect(await exitKey.forget()).toBe(false);
  expect(exitKey.saved).toBe(true);
  expect(mocks.cloud).toHaveBeenCalledOnce();
});

it('ITG-015: a keychain that refuses is said, and the typed key stays', async () => {
  mocks.cloud.mockRejectedValue('no');
  showScreen(ExitKeyPart, { exitKey: new ExitKey(HUB) });
  const field = type('fake-key');
  button('Save on this computer').click();
  await settled();
  expect(document.querySelector('.fault')?.textContent).toContain('Could not update the system credential store.');
  expect(field.value).toBe('fake-key');
});

const FIELD = { key: 'api_key', label: 'API key', secret: true, file: false, required: true, help: 'A key.', link: null, choices: [] };
const connecting = async (ticked: boolean, ok: boolean) => {
  const save = vi.fn().mockResolvedValue(true);
  const api = { connect: vi.fn().mockResolvedValue(ok ? { ok: true, value: {} } : { ok: false, error: { code: 'VALIDATION', message: 'Refused.' } }) };
  showScreen(ConnectAccount, { api, provider: { key: 'vultr', name: 'Vultr', fields: [FIELD] }, replaces: null, ondone: vi.fn(), also: { label: 'Also here', save } });
  type('fake-key');
  if (ticked) document.querySelector<HTMLInputElement>('input[type="checkbox"]')?.click();
  button('Connect').click();
  await settled();
  return save;
};

it('ITG-015: one entry serves both, only when the person ticks it', async () => {
  expect(await connecting(true, true)).toHaveBeenCalledExactlyOnceWith({ api_key: 'fake-key' });
});

it('ITG-015: without the tick the key goes to the hub alone', async () => {
  expect(await connecting(false, true)).not.toHaveBeenCalled();
});

it('ITG-015: a key that the hub refused is not saved on the computer', async () => {
  expect(await connecting(true, false)).not.toHaveBeenCalled();
});
