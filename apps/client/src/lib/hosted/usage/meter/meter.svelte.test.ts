// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { parseUsage, type UsageAnswer } from '../usage';
import { POOL_ANSWER, withBudget } from '../usage.fixture';
import { CLOSE_AFTER_MS, OPEN_AFTER_MS } from './hover.svelte';
import UsageMeter from './UsageMeter.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  vi.useFakeTimers();
  installAnimations();
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  vi.useRealTimers();
  document.body.replaceChildren();
});

const figures = (answer: unknown): UsageAnswer => {
  const usage = parseUsage(answer);
  if (usage === undefined) throw new Error('the fixture must parse');
  return { state: 'figures', usage };
};
const settle = async (ms = 0): Promise<void> => {
  await vi.advanceTimersByTimeAsync(ms);
  flushSync();
};
async function meter(read: () => Promise<UsageAnswer>, store = false): Promise<void> {
  app = mount(UsageMeter, { target: document.body, props: { read, store } });
  await settle();
}
const control = () => document.querySelector<HTMLButtonElement>('button');
const panel = () => document.querySelector<HTMLElement>('[role="group"]:not([inert])');
const words = () => (panel()?.textContent ?? '').replace(/\s+/g, ' ');
const point = (target: Element | null, type: string, pointerType = 'mouse') => {
  target?.dispatchEvent(Object.assign(new MouseEvent(type), { pointerType }));
};

it('HM-T72: names the part used on the icon, and shows what used it while the pointer rests on the icon or the panel', async () => {
  const parts = [{ part: 'compute', always_on: false, percent: 30 }, { part: 'vpn_exit', always_on: false, percent: 12 }];
  await meter(() => Promise.resolve(figures(withBudget({ parts }))));
  expect(control()?.getAttribute('aria-label')).toBe('Monthly usage: 42% used');
  expect(panel()).toBeNull();
  point(control(), 'pointerenter');
  await settle(OPEN_AFTER_MS);
  expect(words()).toMatch(/42% used.*Compute ?30%.*VPN exits ?12%.*Starts again on 1 December/);
  expect(control()?.getAttribute('aria-expanded')).toBe('true');
  point(control(), 'pointerleave');
  await settle(CLOSE_AFTER_MS / 2);
  point(panel(), 'pointerenter');
  await settle(CLOSE_AFTER_MS);
  expect(control()?.getAttribute('aria-expanded')).toBe('true');
  point(panel(), 'pointerleave');
  await settle(CLOSE_AFTER_MS);
  expect(control()?.getAttribute('aria-expanded')).toBe('false');
});

it('HM-T72: a press keeps the panel open with the focus on its link, and Escape gives the focus back', async () => {
  await meter(() => Promise.resolve(figures(POOL_ANSWER)));
  control()?.click();
  await settle();
  expect(document.activeElement?.textContent).toContain('Plan and billing');
  document.activeElement?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  await settle();
  expect(control()?.getAttribute('aria-expanded')).toBe('false');
  expect(document.activeElement).toBe(control());
});

it.each([
  ['the pool has its budget switched off', { ...POOL_ANSWER, budget: undefined }],
  ['the plan has no monthly usage', withBudget({ state: 'no_budget' })],
  ['the figures cannot be read', { ...POOL_ANSWER, budget: null }],
])('HM-T72: shows no icon when %s', async (_, answer) => {
  await meter(() => Promise.resolve(figures(answer)));
  expect(control()).toBeNull();
});

it('HM-T72: keeps the last figures when a later read fails', async () => {
  const read = vi.fn<() => Promise<UsageAnswer>>().mockResolvedValueOnce(figures(POOL_ANSWER)).mockResolvedValue({ state: 'unavailable' });
  await meter(read);
  control()?.click();
  await settle();
  expect(read.mock.calls.length).toBeGreaterThan(1);
  expect(words()).toContain('42% used');
});

it('HM-T72: says what happens at the end of the usage, and points to no payment in the iPhone and iPad app', async () => {
  const paused = figures(withBudget({ state: 'paused', used_percent: 100, warning: 100, extra: { on: false, cap: 0, used: 0, currency: 'usd' } }));
  await meter(() => Promise.resolve(paused), true);
  control()?.click();
  await settle();
  expect(words()).toContain('is paused until 1 December');
  expect(words()).not.toContain('turn on extra use');
});
