// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { ComputePolicyCalls, ComputePolicyInput } from './api';
import ComputePolicyPanel from './ComputePolicyPanel.svelte';
import { POLICY, POLICY_DEVICE } from './fixtures/policy';

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

const button = (label: string) => [...document.querySelectorAll<HTMLButtonElement>('button')].find((item) => item.textContent.trim() === label);

function change(field: HTMLInputElement | null, value: string): void {
  if (field === null) throw new Error('The policy field is visible');
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true }));
}

it('H71 shows the target machine policy and saves its exact schedule and availability settings', async () => {
  const show = vi.fn<ComputePolicyCalls['show']>().mockResolvedValue({ ok: true, value: POLICY });
  const set = vi.fn<ComputePolicyCalls['set']>().mockImplementation(async (deviceId, input) => ({
    ok: true, value: { ...POLICY, ...input, localOnly: input.localOnly ?? POLICY.localOnly, quietHours: input.quietHours ?? null, device: { id: deviceId } },
  }));
  app = mount(ComputePolicyPanel, { target: document.body, props: { deviceId: POLICY_DEVICE, calls: { show, set } } });
  await vi.waitFor(() => expect(document.body.textContent).toContain('22:00–07:00 · America/Los_Angeles'));
  expect(show).toHaveBeenCalledExactlyOnceWith(POLICY_DEVICE);
  expect(document.body.textContent).toContain('Mains only');
  expect(document.body.textContent).toContain('Idle only');
  expect(document.body.textContent).toContain('Change Takes work on this machine.');

  button('Edit policy')?.click();
  await vi.waitFor(() => expect(document.activeElement).toBe(document.querySelector('input[type="number"]')));
  change(document.querySelector('input[type="number"]'), '55');
  change(document.querySelector('input[type="time"]'), '21:00');
  const checkbox = document.querySelector<HTMLInputElement>('input[type="checkbox"]:nth-child(1)');
  expect(checkbox?.checked).toBe(true);
  const local = [...document.querySelectorAll('label')].find((label) => label.textContent.includes('Keep model inference local'));
  local?.querySelector('input')?.click();
  document.querySelector('form')?.dispatchEvent(new SubmitEvent('submit', { bubbles: true, cancelable: true }));
  const expected: ComputePolicyInput = {
    memorySharePercent: 55, diskSharePercent: 80, quietHours: { start: '21:00', end: '07:00', timeZone: 'America/Los_Angeles' },
    mainsOnly: true, idleOnly: true, localOnly: true,
  };
  await vi.waitFor(() => expect(set).toHaveBeenCalledExactlyOnceWith(POLICY_DEVICE, expected));
  await vi.waitFor(() => expect(document.body.textContent).toContain('Policy saved.'));
  expect(document.body.textContent).toContain('Local only');
  expect(document.body.textContent).toContain('21:00–07:00 · America/Los_Angeles');
  expect(document.body.textContent).toContain('Change Takes work on this machine.');
  expect(document.activeElement).toBe(button('Edit policy'));
});

it('H71 keeps the current policy and the draft when the Hub refuses to save', async () => {
  const calls = {
    show: () => Promise.resolve({ ok: true as const, value: POLICY }),
    set: vi.fn<ComputePolicyCalls['set']>().mockResolvedValue({
      ok: false, error: { code: 'FORBIDDEN', message: 'The hub refused this policy change.' },
    }),
  };
  app = mount(ComputePolicyPanel, { target: document.body, props: { deviceId: POLICY_DEVICE, calls } });
  await vi.waitFor(() => expect(button('Edit policy')).toBeDefined());
  button('Edit policy')?.click();
  await vi.waitFor(() => expect(document.querySelector('form')).not.toBeNull());
  change(document.querySelector('input[type="number"]'), '45');
  document.querySelector('form')?.dispatchEvent(new SubmitEvent('submit', { bubbles: true, cancelable: true }));
  await vi.waitFor(() => expect(document.querySelector('[role="alert"]')?.textContent).toBe('The hub refused this policy change.'));
  expect(document.querySelector<HTMLInputElement>('input[type="number"]')?.value).toBe('45');
  button('Cancel')?.click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('70%'));
});
