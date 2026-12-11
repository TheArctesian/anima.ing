// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { Bot, BotsApi } from '../api';
import { aBot, NOW } from '../bots.fixture';
import { BotsState } from '../bots.svelte';
import BotPage from './BotPage.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); unobserve = vi.fn(); disconnect = vi.fn(); });
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
  vi.unstubAllGlobals();
});

function show(bot: Bot, api: Partial<BotsApi> = {}): BotsState {
  const bots = new BotsState({ bots: () => Promise.resolve({ ok: true, value: { bots: [bot], nodes: new Map() } }), ...api } as BotsApi, () => NOW, 'UTC');
  bots.list = [bot];
  if (app !== undefined) void unmount(app);
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(BotPage, { target, props: { bots, bot } });
  flushSync();
  return bots;
}

function button(name: string): HTMLButtonElement {
  return [...document.querySelectorAll<HTMLButtonElement>('button')].find((each) => each.textContent.trim() === name) ?? expect.fail(`no button ${name}`);
}

function type(input: HTMLInputElement, text: string): void {
  input.value = text;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
}

it('R-768: the bot is deleted only after its exact name is written', async () => {
  const remove = vi.fn(() => Promise.resolve({ ok: true as const, value: 'bot-1' }));
  const bots = show(aBot(), { remove });
  button('Delete').click();
  flushSync();
  const confirm = button('Delete the bot');
  expect(confirm.disabled).toBe(true);
  const field = document.querySelector<HTMLInputElement>('[role="alertdialog"] input') ?? expect.fail('no name field');
  type(field, 'triag');
  expect(confirm.disabled).toBe(true);
  type(field, 'triage');
  expect(confirm.disabled).toBe(false);
  confirm.click();
  await vi.waitFor(() => expect(remove).toHaveBeenCalledWith('bot-1', 'triage'));
  await vi.waitFor(() => expect(bots.list).toEqual([]));
});

it('R-768: a bot whose terms are not confirmed says so and offers the confirmation', () => {
  show(aBot({ state: 'WAITING', reason: 'TERMS_NOT_CONFIRMED', terms: null }));
  expect(document.body.textContent).toContain('does not start until you confirm its terms');
  button('Confirm the terms').click();
  flushSync();
  expect(document.querySelector('[role="dialog"]')?.textContent).toContain('signed in with your own account');
});

it('THR-272: the caution shows at 16 active workers and not below', () => {
  show(aBot({ activeRun: 'th-1', activeWorkers: 15 }));
  expect(document.body.textContent).not.toContain('cyberpsychosis');
  document.body.innerHTML = '';
  show(aBot({ activeRun: 'th-1', activeWorkers: 16 }));
  expect(document.body.textContent).toContain('16 workers are active');
});

it('THR-268: "Who may ask" sends the new list by numeric ID with the revision that was read', async () => {
  const askers = vi.fn((_id: string, _revision: number, accounts: readonly string[]) => Promise.resolve({ ok: true as const, value: aBot({ revision: 4, askers: accounts.map((account) => ({ account, login: null })) }) }));
  show(aBot(), { askers });
  const field = document.querySelector<HTMLInputElement>('input[aria-label="GitHub account ID to add"]') ?? expect.fail('no account field');
  type(field, '2002');
  field.form?.requestSubmit();
  await vi.waitFor(() => expect(askers).toHaveBeenCalledWith('bot-1', 3, ['1001', '2002']));
});
