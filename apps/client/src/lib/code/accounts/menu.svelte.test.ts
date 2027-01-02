// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { anAccount } from '$lib/integrations/agents/accounts.fixture';
import type { BotsApi } from '../bots/api';
import { aBot, NOW } from '../bots/bots.fixture';
import { BotsState } from '../bots/bots.svelte';
import BotForm from '../bots/form/BotForm.svelte';
import { useScreen } from '../screen.fixture';
import type { SessionsApi } from '../sessions/api';
import { SessionsState } from '../sessions/sessions.svelte';
import SessionStart from '../sessions/start/SessionStart.svelte';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));
vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (original) => (await import('../screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
beforeEach(() => {
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); unobserve = vi.fn(); disconnect = vi.fn(); });
});

const of = { program: 'claude_code' } as const;
const WORK = anAccount({ ...of, label: 'Work' });
const PERSONAL = anAccount({ ...of, id: 'a2', label: 'Personal', isDefault: false });
const LAB = anAccount({ ...of, id: 'a3', label: 'Lab key', kind: 'API_KEY', isDefault: false, state: 'NEEDS_SIGN_IN', failure: 'REFUSED', lastFailedAt: NOW.toISOString() });
const RUNNER = { hubRunner: { state: 'READY', version: '1', slots: 2, activeRuns: 0, programs: [], memoryMib: null, processors: null, seenAt: null, egress: 'RESTRICTED' } };

function hubWith(accounts: readonly object[], more: Record<string, unknown> = {}) {
  const answers: Record<string, unknown> = { CodeHubAccounts: { hubAgentAccounts: accounts }, CodeHubRunner: RUNNER, ...more };
  const fake = fakeHub(answers);
  mocks.hub = fake.hub;
  return { ...fake, answers };
}

function form() {
  const make = vi.fn<BotsApi['make']>(() => Promise.resolve({ ok: true, value: aBot() }));
  const api = {
    make,
    bots: () => Promise.resolve({ ok: true, value: { bots: [], nodes: new Map() } }),
    choices: () => Promise.resolve({ ok: true, value: { projects: { edges: [] }, devices: { edges: [] }, agentThreadStartTargets: [] } }),
    runner: () => Promise.resolve({ ok: true, value: RUNNER.hubRunner }),
  } as unknown as BotsApi;
  const bots = new BotsState(api, () => NOW, 'UTC');
  bots.review({ name: 'triage', instructions: 'Label.', projectId: 'p1', repositoryId: 'r1', missing: [] });
  bots.loaded = true;
  showScreen(BotForm, { bots });
  return { bots, make };
}

const chip = () => document.querySelector<HTMLButtonElement>('button[aria-label^="Account"]');
const named = (words: string) => [...document.querySelectorAll<HTMLButtonElement>('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent).trim().startsWith(words)) ?? expect.fail(`no ${words}`);
function press(button: HTMLElement | null): void {
  (button ?? expect.fail('no button')).click();
  flushSync();
}
const option = (name: string) => [...document.querySelectorAll<HTMLElement>('[role="option"]')].find((each) => each.textContent.includes(name));

it('THR-342: New bot shows no account with one, and with two starts on the default', async () => {
  const { requests } = hubWith([WORK]);
  form();
  await vi.waitFor(() => expect(requests.some(({ operation }) => operation === 'CodeHubAccounts')).toBe(true));
  await Promise.resolve();
  flushSync();
  expect(chip()).toBeNull();
  hubWith([WORK, PERSONAL]);
  form();
  await vi.waitFor(() => expect(chip()?.getAttribute('aria-label')).toBe('Account: Work'));
});

it('THR-342: New bot makes the bot with the account that the person picked', async () => {
  hubWith([WORK, PERSONAL]);
  const { make } = form();
  await vi.waitFor(() => expect(chip()).not.toBeNull());
  press(chip());
  press(option('Personal') ?? null);
  expect(chip()?.getAttribute('aria-label')).toBe('Account: Personal');
  press(named('Create'));
  await vi.waitFor(() => expect(make).toHaveBeenCalledWith(expect.objectContaining({ account: 'a2' })));
});

it('THR-345, THR-348: a refused account cannot be picked; its new key is given in the menu, makes no bot, and the account is then chosen', async () => {
  const { answers, requests } = hubWith([WORK, LAB], { CodeHubAccountKey: { addHubAgentAccountKey: { id: 'a3' } } });
  const { make } = form();
  await vi.waitFor(() => expect(chip()).not.toBeNull());
  press(chip());
  expect(option('Lab key')).toBeUndefined();
  expect(document.body.textContent).toContain('Anthropic refused it');
  press(named('Change the key: Lab key'));
  const field = document.querySelector<HTMLInputElement>('input[type="password"]') ?? expect.fail('no field');
  document.body.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true }));
  flushSync();
  expect(document.contains(field), 'a press outside keeps the step').toBe(true);
  field.value = 'a-new-key';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  answers['CodeHubAccounts'] = { hubAgentAccounts: [WORK, { ...LAB, state: 'NOT_USED', failure: null }] };
  field.form?.requestSubmit();
  await vi.waitFor(() => expect(chip()?.getAttribute('aria-label')).toBe('Account: Lab key'));
  expect(requests.find(({ operation }) => operation === 'CodeHubAccountKey')?.variables).toMatchObject({ account: 'a3' });
  expect(make).not.toHaveBeenCalled();
  expect(document.querySelector<HTMLInputElement>('input[aria-label="Name"]')?.value).toBe('triage');
});

it('THR-345: a refused default says it beside the draft, with its repair', async () => {
  hubWith([{ ...WORK, kind: 'API_KEY', state: 'NEEDS_SIGN_IN', failure: 'REFUSED', lastFailedAt: null }, PERSONAL]);
  form();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Anthropic refused Work.'));
  press(named('Change the key'));
  expect(document.querySelector('input[type="password"]')).not.toBeNull();
});

it('R-782: a hub whose own computer runs the work offers no account', async () => {
  const { requests } = hubWith([WORK, PERSONAL], { CodeHubRunner: { hubRunner: { ...RUNNER.hubRunner, slots: 0 } } });
  let shown = false;
  const watch = new MutationObserver(() => { shown ||= chip() !== null; });
  watch.observe(document.body, { childList: true, subtree: true });
  form();
  await vi.waitFor(() => expect(requests.some(({ operation }) => operation === 'CodeHubRunner')).toBe(true));
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
  watch.disconnect();
  expect(shown, 'the menu does not show and go again').toBe(false);
  expect(chip()).toBeNull();
});

it('THR-342, THR-291: New session says that a named account runs on the hub when any device was chosen', async () => {
  hubWith([WORK, PERSONAL]);
  const choices = () => Promise.resolve({ ok: true as const, value: { targets: [], hubProjects: [], projects: [], devices: [] } });
  showScreen(SessionStart, { sessions: new SessionsState({ choices } as unknown as SessionsApi) });
  await vi.waitFor(() => expect(chip()).not.toBeNull());
  expect(document.body.textContent).not.toContain('it runs on the hub');
  press(chip());
  press(option('Personal') ?? null);
  expect(document.body.textContent).toContain('With Personal it runs on the hub, because the hub holds that account.');
});
