// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { Hub } from '$lib/hub/hub';
import { anAccount, KEY } from '$lib/integrations/agents/accounts.fixture';
import type { BotsApi } from '../bots/api';
import { aBot, NOW } from '../bots/bots.fixture';
import { BotsState } from '../bots/bots.svelte';
import PhoneBot from '../mobile/bots/PhoneBot.svelte';
import MobileCode from '../mobile/MobileCode.svelte';
import { button, fill, select } from '../mobile/remote/write.fixture';

let hub: Hub;
let app: ReturnType<typeof mount> | undefined;
vi.mock('$app/state', () => ({ page: { url: new URL('https://hub.test/code?new') } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));
vi.mock('motion', async (original) => (await import('../screen.fixture')).fakeMotion(original));

beforeEach(installAnimations);
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
  localStorage.clear();
  vi.restoreAllMocks();
});

const WORK = anAccount({ label: 'Work' });
const PERSONAL = anAccount({ id: 'a2', label: 'Personal', isDefault: false });
const RUNNER = { state: 'READY', slots: 2, activeRuns: 0, programs: [{ program: 'codex', installed: true, version: '1.0' }] };

async function openHub(accounts: readonly object[]) {
  const fake = fakeHub({
    MobileRemoteOperator: { me: { id: 'operator-a' } }, MobileRemoteTargets: { agentThreadStartTargets: [] },
    CodeHubRunner: { hubRunner: RUNNER }, CodeHubSignIns: { hubAgentSignIns: [] }, CodeHubAccounts: { hubAgentAccounts: accounts },
    CodeSessionStartChoices: { agentThreadStartTargets: [], devices: { edges: [] }, projects: { edges: [{ node: { repositories: [{ fullName: 'owner/site' }] } }] } },
    MobileHubStart: { code: 'unreachable', message: 'Lost response' },
  });
  hub = fake.hub;
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body, props: {} });
  await vi.waitFor(() => { button('Choose workspace'); });
  button('Choose workspace').click();
  flushSync();
  [...document.querySelectorAll('summary')].find((each) => each.textContent.includes('Run on the hub'))?.click();
  await vi.waitFor(() => { button('Use hub · Supervised'); });
  button('Codex').click();
  flushSync();
  return fake.requests;
}

function use(): void {
  select(0, 1);
  flushSync();
  document.querySelector<HTMLInputElement>('input[type=checkbox]')?.click();
  flushSync();
  button('Use hub · Supervised').click();
  flushSync();
}

it('THR-342: the phone starts a session on the hub with the picked account, and keeps its name to itself', async () => {
  const requests = await openHub([WORK, PERSONAL]);
  expect(document.body.textContent).toContain('Account: Work');
  document.querySelector<HTMLButtonElement>('section[aria-label="Account"] button')?.click();
  flushSync();
  [...document.querySelectorAll<HTMLElement>('[role="option"]')].find((each) => each.textContent.includes('Personal'))?.click();
  flushSync();
  use();
  expect(document.body.textContent).toContain('Hub · Personal');
  fill('Review site');
  flushSync();
  button('Start thread').click();
  await vi.waitFor(() => {
    const input = requests.find((each) => each.operation === 'MobileHubStart')?.variables['input'];
    expect(input).toMatchObject({ device: null, program: 'codex', account: 'a2' });
    expect(input).not.toHaveProperty('accountName');
  });
});

it('THR-344: an API key alone is enough to start from the phone, with no menu', async () => {
  await openHub([{ ...KEY, isDefault: true }]);
  expect(document.body.textContent).toContain('API key. OpenAI bills each request.');
  expect(document.body.textContent).not.toContain('No sign-in on the hub');
  expect(document.querySelector('section[aria-label="Account"] button')).toBeNull();
  use();
  expect(document.querySelector('textarea')).not.toBeNull();
});

it('THR-342: the phone says that the account of a bot was removed, and one press repairs it', async () => {
  const place = { anyDevice: false, deviceId: null, folder: null };
  const bot = aBot({ place, program: 'codex', hubAccount: 'gone', state: 'BROKEN', reason: 'HUB_SIGN_IN_MISSING' });
  const change = vi.fn<BotsApi['change']>(() => Promise.resolve({ ok: true, value: { ...bot, hubAccount: null } }));
  const bots = new BotsState({ change, triggers: () => Promise.resolve({ ok: true, value: [] }) } as unknown as BotsApi, () => NOW, 'UTC');
  hub = fakeHub({ CodeHubAccounts: { hubAgentAccounts: [WORK, PERSONAL] }, CodeHubRunner: { hubRunner: RUNNER } }).hub;
  app = mount(PhoneBot, { target: document.body, props: { bots, bot } });
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Its account was removed'); });
  button('Use Work').click();
  await vi.waitFor(() => { expect(change).toHaveBeenCalledWith('bot-1', 3, expect.objectContaining({ account: null })); });
});
