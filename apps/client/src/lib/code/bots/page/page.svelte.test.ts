// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { useScreen } from '../../screen.fixture';
import type { Bot, BotsApi } from '../api';
import { aBot, NOW } from '../bots.fixture';
import { BotsState } from '../bots.svelte';
import { fakeHub } from '$lib/devices/hub.fixture';
import { anAccount } from '$lib/integrations/agents/accounts.fixture';
import { BotAccount } from '../../accounts/bot.svelte';
import BotPage from './BotPage.svelte';

vi.mock('motion', async (original) => (await import('../../screen.fixture')).fakeMotion(original));

const showScreen = useScreen();

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); unobserve = vi.fn(); disconnect = vi.fn(); });
});

function show(bot: Bot, api: Partial<BotsApi> = {}, held: readonly object[] = []): BotsState {
  const bots = new BotsState({ bots: () => Promise.resolve({ ok: true, value: { bots: [bot], nodes: new Map() } }), ...api } as BotsApi, () => NOW, 'UTC');
  bots.list = [bot];
  const account = new BotAccount(fakeHub({ CodeHubAccounts: { hubAgentAccounts: held } }).hub, bots, () => bot);
  void account.menu.load();
  showScreen(BotPage, { bots, bot, account });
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

const ON_HUB = { place: { anyDevice: false, deviceId: null, folder: null } };
const WORK = anAccount({ program: 'claude_code', label: 'Work' });
const PERSONAL = anAccount({ id: 'a2', program: 'claude_code', label: 'Personal', isDefault: false });
const HUB_READS: Partial<BotsApi> = {
  runner: () => Promise.resolve({ ok: false, error: { code: 'unreachable', message: '' } }),
  signIns: () => Promise.resolve({ ok: true, value: [] }),
};

it('THR-342: a bot whose account was removed says so, and one press gives it the default account', async () => {
  const change = vi.fn<BotsApi['change']>(() => Promise.resolve({ ok: true, value: aBot(ON_HUB) }));
  show(aBot({ ...ON_HUB, hubAccount: 'gone', state: 'BROKEN', reason: 'HUB_SIGN_IN_MISSING' }), { ...HUB_READS, change }, [WORK, PERSONAL]);
  await vi.waitFor(() => expect(document.body.textContent).toContain('The account of this bot was removed'));
  expect(document.body.textContent).toContain('This bot has no account');
  button('Use Work').click();
  await vi.waitFor(() => expect(change).toHaveBeenCalledOnce());
  expect(change.mock.calls[0]?.[2]).toMatchObject({ account: null, name: 'triage', place: null, schedule: { time: '09:00' } });
});

it('THR-342: the page of a bot names its account when there is a choice, and its menu changes it', async () => {
  const change = vi.fn<BotsApi['change']>(() => Promise.resolve({ ok: true, value: aBot(ON_HUB) }));
  show(aBot(ON_HUB), { ...HUB_READS, change }, [WORK, PERSONAL]);
  await vi.waitFor(() => expect(document.body.textContent).toContain('The hub runs it with Work'));
  document.querySelector<HTMLButtonElement>('button[aria-label="Account: Work"]')?.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 0 }));
  flushSync();
  [...document.querySelectorAll<HTMLButtonElement>('[role="option"]')].find((each) => each.textContent.includes('Personal'))?.click();
  await vi.waitFor(() => expect(change).toHaveBeenCalledWith('bot-1', 3, expect.objectContaining({ account: 'a2' })));
});

it('THR-342: with one account the page of a bot shows no menu of accounts', async () => {
  show(aBot(ON_HUB), HUB_READS, [WORK]);
  await vi.waitFor(() => expect(document.body.textContent).toContain('The hub runs it with your Claude Code account'));
  expect(document.querySelector('button[aria-label^="Account"]')).toBeNull();
});
