// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, test, vi } from 'vitest';
import type { AppleStore } from '$lib/desktop/cloud/shell';
import { answer, refusal } from '$lib/hosted/account';
import AppleSoloRows from './AppleSoloRows.svelte';
import { endedOf, paidText, soloOf, type AppleSolo } from './solo';

const OFFER: AppleSolo = { state: 'offer', price: '¤1.00', period: 'month' };
const PAID: AppleSolo = { state: 'apple', until: new Date('2027-02-15T10:00:00Z'), renews: true, failed: false };
let app: Record<string, unknown> | undefined;

afterEach(() => {
  if (app !== undefined) void unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  await new Promise((done) => setTimeout(done));
  flushSync();
}

async function show(shown: AppleSolo[], more: Partial<AppleStore> = {}): Promise<{ changed: ReturnType<typeof vi.fn> }> {
  const changed = vi.fn();
  const store: AppleStore = {
    solo: () => Promise.resolve(answer((shown.length > 1 ? shown.shift() : shown[0]) ?? OFFER)),
    subscribe: () => Promise.resolve(answer('solo')),
    restore: () => Promise.resolve(answer('nothing')),
    manage: () => Promise.resolve(answer(true)),
    ...more,
  };
  app = mount(AppleSoloRows, { target: document.body, props: { store, onchange: changed } });
  await settle();
  return { changed };
}

const button = (name: string): HTMLButtonElement | undefined => [...document.querySelectorAll('button')].find((one) => one.textContent.trim() === name);
const text = (): string => document.body.textContent.replace(/\s+/g, ' ');

test('the offer gives the price of the App Store, the length, the renewal, the terms and the privacy policy before Subscribe', async () => {
  await show([OFFER]);
  expect(text()).toContain('¤1.00 a month. It renews each month until you cancel in your Apple Account.');
  expect([...document.querySelectorAll('a')].map((link) => link.textContent)).toEqual(['Terms', 'Privacy policy']);
  expect(button('Subscribe')).toBeDefined();
  expect(button('Restore purchases')).toBeDefined();
});

test('after a purchase the row manages the subscription and the figures are read again', async () => {
  const { changed } = await show([OFFER, PAID]);
  button('Subscribe')?.click();
  await settle();
  expect(changed).toHaveBeenCalledOnce();
  expect(button('Manage subscription')).toBeDefined();
  expect(button('Subscribe')).toBeUndefined();
  expect(document.querySelector('[role=status]')?.textContent).toBe('Your hub is on Solo.');
});

test('a purchase that the person closed says nothing, and one that failed says so', async () => {
  await show([OFFER], { subscribe: () => Promise.resolve(refusal('cancelled')) });
  button('Subscribe')?.click();
  await settle();
  expect(document.querySelector('[role=alert], [role=status]')).toBeNull();
  if (app !== undefined) void unmount(app);
  await show([OFFER], { subscribe: () => Promise.resolve(refusal('refused')) });
  button('Subscribe')?.click();
  await settle();
  expect(document.querySelector('[role=alert]')?.textContent).toContain('did not finish the purchase');
});

test('nothing is sold to an account that pays with a card, or while nothing is for sale', async () => {
  for (const state of ['card', 'off'] as const) {
    await show([{ state }]);
    expect(document.querySelector('button')).toBeNull();
    if (app !== undefined) void unmount(app);
    app = undefined;
  }
});

test('an answer of another form is no answer', () => {
  expect(soloOf({ state: 'offer', price: '', period: 'month' })).toBeUndefined();
  expect(soloOf({ state: 'offer', price: '¤1', period: 'week' })).toBeUndefined();
  expect(soloOf({ state: 'gift' })).toBeUndefined();
  expect(endedOf('toString')).toBeUndefined();
});

test('a cancelled subscription says until when Solo runs', () => {
  expect(paidText({ ...PAID, renews: false } as Extract<AppleSolo, { state: 'apple' }>, 'en-GB')).toBe('You cancelled Solo. It runs until 15 February 2027, and then your hub is free.');
});
