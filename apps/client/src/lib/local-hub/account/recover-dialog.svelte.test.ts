// @vitest-environment jsdom
import { flushSync, tick } from 'svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import type { createLocalAccount, newTotp } from '$lib/desktop/local-hub/shell';
import RecoverDialog from './RecoverDialog.svelte';

// No native account, approval prompt or hub. Exercise the handoff between the two real steps.
const shell = vi.hoisted(() => ({
  newTotp: vi.fn<typeof newTotp>(),
  createLocalAccount: vi.fn<typeof createLocalAccount>(),
}));
vi.mock('$lib/desktop/local-hub/shell', async (original) => ({
  ...shell,
  localHubMessage: (await original<typeof import('$lib/desktop/local-hub/shell')>()).localHubMessage,
}));
vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const show = useScreen();
const password = 'synthetic password';
const secret = 'FAKEFAKEFAKEFAKE';

beforeEach(() => {
  shell.newTotp.mockReset().mockImplementation(async name => ({
    ok: true, value: { secret, uri: `otpauth://totp/Test:${name}?secret=${secret}` },
  }));
  shell.createLocalAccount.mockReset().mockResolvedValue({ ok: true, value: null });
});

function open() {
  const onrecovered = vi.fn();
  const onclose = vi.fn();
  show(RecoverDialog, { onrecovered, onclose });
  const dialog = document.querySelector<HTMLElement>('[role="dialog"]') ?? expect.fail('Missing recovery dialog');
  return { dialog, onrecovered, onclose };
}

function button(label: string) {
  return [...document.querySelectorAll('button')].find(node => node.textContent.trim() === label)
    ?? expect.fail(`Missing ${label}`);
}

async function continueWith(name: string) {
  const fields = document.querySelectorAll<HTMLInputElement>('form input');
  expect(fields).toHaveLength(3);
  for (const field of fields) {
    field.value = field.type === 'password' ? password : name;
    field.dispatchEvent(new Event('input', { bubbles: true }));
  }
  button('Continue').click();
  await tick();
  flushSync();
}

function enterCode(code: string) {
  const box = document.querySelector('[role="group"] input') ?? expect.fail('Missing code input');
  const event = new Event('paste', { bubbles: true, cancelable: true });
  Object.defineProperty(event, 'clipboardData', { value: { getData: () => code } });
  box.dispatchEvent(event);
}

function expectBlankAccount(dialog: HTMLElement) {
  expect(dialog.textContent).toContain('New name and password');
  expect([...dialog.querySelectorAll('input')].map(input => input.value)).toEqual(['', '', '']);
  expect(dialog.querySelector('code, svg[role="img"], [role="group"] input')).toBeNull();
}

it('FRN-007: an outside press cannot discard recovery, while Escape requests closure without saving', () => {
  const { dialog, onclose, onrecovered } = open();
  expect(dialog.getAttribute('aria-modal')).toBe('true');
  const title = dialog.getAttribute('aria-labelledby') ?? expect.fail('Missing dialog label');
  expect(document.getElementById(title)?.textContent).toBe('Recover account');
  const frame = dialog.parentElement ?? expect.fail('Missing dialog frame');
  frame.dispatchEvent(new Event('pointerdown', { bubbles: true }));
  expect(onclose).not.toHaveBeenCalled();
  dialog.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  expect(onclose).toHaveBeenCalledOnce();
  expect(shell.newTotp).not.toHaveBeenCalled();
  expect(shell.createLocalAccount).not.toHaveBeenCalled();
  expect(onrecovered).not.toHaveBeenCalled();
});

it('FRN-007: a refused key can be retried for the same account without saving or closing', async () => {
  shell.newTotp.mockResolvedValueOnce({ ok: false, problem: 'failed', message: 'Key unavailable.' });
  const { dialog, onclose, onrecovered } = open();
  await continueWith('sample');
  await vi.waitFor(() => expect(dialog.querySelector('[role="alert"]')?.textContent).toBe('Key unavailable.'));
  expect(dialog.querySelector('input, code, svg[role="img"]')).toBeNull();
  button('Retry').click();
  await vi.waitFor(() => expect(dialog.querySelector('[role="group"] input')).not.toBeNull());
  expect(dialog.querySelector('[role="alert"]')?.textContent).toBe('');
  expect(shell.newTotp.mock.calls).toEqual([['sample'], ['sample']]);
  expect(shell.createLocalAccount).not.toHaveBeenCalled();
  expect(onrecovered).not.toHaveBeenCalled();
  expect(onclose).not.toHaveBeenCalled();
});

it('LOG-007: Back removes the key and clears the account before starting a different recovery', async () => {
  const { dialog, onclose, onrecovered } = open();
  await continueWith('first');
  await vi.waitFor(() => expect(dialog.querySelector('code')).not.toBeNull());
  expect(dialog.querySelector('input[type="password"]')).toBeNull();
  button('Back').click();
  flushSync();
  expectBlankAccount(dialog);
  await continueWith('second');
  expect(shell.newTotp.mock.calls).toEqual([['first'], ['second']]);
  expect(shell.createLocalAccount).not.toHaveBeenCalled();
  expect(onrecovered).not.toHaveBeenCalled();
  expect(onclose).not.toHaveBeenCalled();
});

it('FRN-007: a busy shell does not finish recovery and a later save reports success exactly once', async () => {
  shell.createLocalAccount.mockResolvedValueOnce({ ok: false, problem: 'busy', message: 'Busy.' });
  const { dialog, onclose, onrecovered } = open();
  await continueWith('sample');
  await vi.waitFor(() => expect(dialog.querySelector('[role="group"] input')).not.toBeNull());
  enterCode('111111');
  await vi.waitFor(() => expect(dialog.querySelector('[role="alert"]')?.textContent).toBe('Wait a minute, then retry.'));
  expect(onrecovered).not.toHaveBeenCalled();
  expect(shell.createLocalAccount).toHaveBeenCalledOnce();
  enterCode('222222');
  await vi.waitFor(() => expect(onrecovered).toHaveBeenCalledOnce());
  expect(shell.createLocalAccount).toHaveBeenCalledTimes(2);
  expect(shell.createLocalAccount).toHaveBeenLastCalledWith({ name: 'sample', password, secret, code: '222222' });
  expect(shell.newTotp).toHaveBeenCalledOnce();
  expect(onclose).not.toHaveBeenCalled();
  expectBlankAccount(dialog);
});

it('FRN-007: Back and repeated codes cannot change steps or submit twice while the shell decides', async () => {
  const pending = Promise.withResolvers<Awaited<ReturnType<typeof createLocalAccount>>>();
  shell.createLocalAccount.mockReturnValueOnce(pending.promise);
  const { dialog, onclose, onrecovered } = open();
  await continueWith('sample');
  await vi.waitFor(() => expect(dialog.querySelector('[role="group"] input')).not.toBeNull());
  enterCode('111111');
  await vi.waitFor(() => expect(button('Back').getAttribute('aria-disabled')).toBe('true'));
  button('Back').click();
  flushSync();
  enterCode('222222');
  await tick();
  expect(dialog.textContent).toContain('Saving the account');
  expect(shell.createLocalAccount).toHaveBeenCalledOnce();
  expect(onrecovered).not.toHaveBeenCalled();
  pending.resolve({ ok: false, problem: 'cancelled', message: 'Cancelled.' });
  await vi.waitFor(() => expect(dialog.querySelector('[role="alert"]')?.textContent).toBe('Recovery was cancelled. Nothing changed.'));
  expect(button('Back').getAttribute('aria-disabled')).not.toBe('true');
  button('Back').click();
  flushSync();
  expectBlankAccount(dialog);
  expect(onrecovered).not.toHaveBeenCalled();
  expect(onclose).not.toHaveBeenCalled();
});
