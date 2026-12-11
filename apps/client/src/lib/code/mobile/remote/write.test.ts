// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import MobileCode from '../MobileCode.svelte';
import { button, select, fill, resumeStart } from './write.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
beforeEach(installAnimations);

const DEVICE = 'device-a';
const THREAD = 'thread-a';
const PROCESS = 'process-a';
const STOP = { kind: 'interrupt', process: PROCESS, turn: 'turn-a' };
const REQUEST = { kind: 'approval', id: 'approval-a', subject: 'Run the tests?', decisions: ['allow_once', 'decline'] };
const QUESTION = {
  kind: 'question', id: 'question-a', subject: 'Test settings',
  questions: [{ key: 'scope', text: 'Which checks?', choices: [{ id: 'fast', label: 'Quick checks' }], many: false, freeText: true }],
};
const TARGET = { device: DEVICE, project: 'project-a', folder: '/work/project', program: 'codex', expiresAt: '2099-01-01T00:00:00Z' };
const STARTED = { state: 'started', binding: 'waiting', thread: null, firstCommand: 'first-a', cause: null };

let url: URL;
let hub: Hub;
let app: ReturnType<typeof mount> | undefined;
vi.mock('$app/state', () => ({ page: { get url() { return url; } } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));

function open(answers: Record<string, unknown>, search = '', endpoint = 'https://hub.test/graphql') {
  url = new URL(`https://hub.test/code${search}`);
  answers['MobileRemoteOperator'] ??= { me: { id: 'operator-a' } };
  const mock = fakeHub(answers);
  hub = { ...mock.hub, address: { ...mock.hub.address, http: endpoint } };
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body });
  return mock.requests;
}


function inputs(requests: ReturnType<typeof open>, name: string) {
  return requests.filter(({ operation }) => operation === name).map(({ variables }) => variables['input']);
}

async function leave(): Promise<void> {
  if (app !== undefined) await unmount(app);
  app = undefined;
}

afterEach(async () => {
  await leave();
  localStorage.clear();
  vi.restoreAllMocks();
});

it('retries the same start and only offers to open the thread after the hub binds it', async () => {
  const answers: Record<string, unknown> = {
    MobileThreadInbox: { agentThreads: { nodes: [], pageInfo: { hasNextPage: false } } },
    MobileRemoteTargets: { agentThreadStartTargets: [TARGET] },
    MobileRemoteStart: { code: 'unreachable', message: 'The response was lost.' },
  };
  const requests = open(answers, '?new');
  await vi.waitFor(() => { button('Project and access'); });
  button('Project and access').click();
  await vi.waitFor(() => { expect(document.querySelector('.targets')?.textContent).toContain(TARGET.folder); });
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  select(0, 1);
  flushSync();
  button('Done').click();
  fill('Run the checkout tests');
  await vi.waitFor(() => { expect(button('Start thread').disabled).toBe(false); });
  button('Start thread').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('The response was lost.'); });

  const [initial] = inputs(requests, 'MobileRemoteStart');
  expect(initial).toMatchObject({
    launch: expect.stringMatching(/^[a-f0-9-]{36}$/u), device: DEVICE, project: 'project-a', folder: TARGET.folder,
    program: 'codex', access: 'ask', prompt: 'Run the checkout tests',
  });
  answers['MobileRemoteStart'] = { startAgentThread: STARTED };
  button('Retry same start').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Waiting for it to appear on the hub.'); });
  expect(inputs(requests, 'MobileRemoteStart')).toEqual([initial, initial]);
  expect(document.querySelector('a[href*="thread="]')).toBeNull();

  answers['MobileRemoteLaunch'] = { agentThreadLaunch: { ...STARTED, binding: 'bound', thread: THREAD } };
  window.dispatchEvent(new Event('online'));
  const link = await vi.waitFor(() => {
    const threadLink = document.querySelector<HTMLAnchorElement>(`a[href="/code?thread=${THREAD}"]`);
    if (threadLink === null) throw new Error('Missing confirmed thread link');
    expect(threadLink.textContent).toBe('Open thread');
    return threadLink;
  });
  link.addEventListener('click', (event) => { event.preventDefault(); }, { once: true });
  flushSync(() => { link.click(); });
  expect(localStorage.length).toBe(0);
  expect([...document.querySelectorAll('[role="dialog"] h2')].map((heading) => heading.textContent?.trim())).not.toContain('History');
});

function conversation(offer: unknown): Record<string, unknown> {
  return {
    MobileThreadSnapshot: {
      agentThread: {
        summary: { id: THREAD, deviceId: DEVICE, program: 'codex', state: 'needs_you', title: 'Check checkout', repository: null },
        entries: [{ sequence: '1', content: { change: 'asked', request: 'approval-a', detail: { kind: 'command', subject: 'Run tests' } } }],
        lastSequence: '1',
      },
    },
    MobileRemoteControl: { agentThreadControl: { thread: THREAD, offer } },
  };
}

it('keeps an authorized desk thread read-only when the server offers no control', async () => {
  const requests = open(conversation(null), `?thread=${THREAD}`);
  await vi.waitFor(() => {
    expect(requests).toContainEqual({ operation: 'MobileRemoteControl', variables: { thread: THREAD } });
    expect(document.body.textContent).toContain('Open the thread on its computer to respond.');
  });
  expect(document.querySelector('textarea')).toBeNull();
  expect([...document.querySelectorAll('button')].map((element) => element.textContent?.trim()))
    .not.toContain('Stop the turn');
});

it('binds each answer and stop to the live offer while keeping a follow-up pending', async () => {
  const offer = { process: PROCESS, revision: 5, actions: ['prompt', 'answer', 'stop'], requests: [REQUEST, QUESTION], stopTargets: [STOP] };
  const recorded = { state: 'recorded', cause: null };
  const replies = {
    ...conversation({ ...offer, requests: [] }),
    MobileRemotePrompt: { sendAgentThreadPrompt: { state: 'waiting', cause: null } },
    MobileRemoteAnswer: { answerAgentThreadRequest: recorded },
    MobileRemoteStop: { stopAgentThread: recorded },
  };
  const requests = open(replies, `?thread=${THREAD}`);
  await vi.waitFor(() => { expect(document.querySelector('textarea')).not.toBeNull(); });
  const followUp = document.querySelectorAll('textarea')[0];
  if (followUp === undefined) throw new Error('Missing follow-up field');
  followUp.value = 'Compare the fixtures';
  followUp.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => { expect(button('Send follow-up').disabled).toBe(false); });
  button('Send follow-up').click();
  await vi.waitFor(() => { expect(inputs(requests, 'MobileRemotePrompt')).toHaveLength(1); });
  Object.assign(replies, conversation(offer));
  window.dispatchEvent(new Event('online'));
  await vi.waitFor(() => { button('Decline'); });
  expect(document.querySelector('textarea')).toBeNull();
  expect(document.body.textContent).toContain('1 more');
  button('Decline').click();
  await vi.waitFor(() => { button('Send answer'); });
  const quickChecks = [...document.querySelectorAll('label')].find((label) => label.textContent?.trim() === 'Quick checks');
  quickChecks?.querySelector('input')?.click();
  button('Send answer').click();
  button('Stop the turn').click();

  await vi.waitFor(() => {
    expect(inputs(requests, 'MobileRemotePrompt')).toHaveLength(1);
    expect(inputs(requests, 'MobileRemoteAnswer')).toHaveLength(2);
    expect(inputs(requests, 'MobileRemoteStop')).toHaveLength(1);
  });
  const [prompt] = inputs(requests, 'MobileRemotePrompt');
  const sentAnswers = inputs(requests, 'MobileRemoteAnswer');
  const [stop] = inputs(requests, 'MobileRemoteStop');
  expect(prompt).toMatchObject({ thread: THREAD, prompt: 'Compare the fixtures' });
  expect(sentAnswers).toMatchObject([
    { thread: THREAD, process: PROCESS, revision: 5, request: 'approval-a', answer: { kind: 'approval', decision: 'decline' } },
    { thread: THREAD, process: PROCESS, revision: 5, request: 'question-a', answer: { kind: 'question', answers: [{ key: 'scope', values: [{ kind: 'choice', id: 'fast' }] }] } },
  ]);
  expect(stop).toMatchObject({ thread: THREAD, target: STOP });
  expect(new Set([prompt, ...sentAnswers, stop].map((input) => (input as { command: string }).command)).size).toBe(4);
});


it('retains an ambiguous start through later auth refusal and restores only its receipt in the original scope', async () => {
  const answers: Record<string, unknown> = {
    MobileThreadInbox: { agentThreads: { nodes: [], pageInfo: { hasNextPage: false } } },
    MobileRemoteTargets: { agentThreadStartTargets: [TARGET] },
    MobileRemoteStart: { code: 'unreachable', message: 'The response was lost.' },
  };
  const requests = open(answers, '?new');
  await vi.waitFor(() => { button('Project and access'); });
  button('Project and access').click();
  await vi.waitFor(() => { expect(document.querySelector('.targets')?.textContent).toContain(TARGET.folder); });
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  select(0, 1);
  flushSync();
  button('Done').click();
  fill('Sensitive synthetic prompt');
  await vi.waitFor(() => { expect(button('Start thread').disabled).toBe(false); });
  button('Start thread').click();
  await vi.waitFor(() => { button('Retry same start'); });

  answers['MobileRemoteStart'] = { code: 'UNAUTHENTICATED', message: 'Sign in again.' };
  button('Retry same start').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Sign in again.'); });
  expect(button('Start thread').disabled).toBe(true);
  const [first, retry] = inputs(requests, 'MobileRemoteStart');
  expect(retry).toEqual(first);
  const { launch } = first as { launch: string };
  expect(Object.values(localStorage)).toEqual([launch]);
  expect(Object.keys(localStorage).join()).not.toContain('Sensitive synthetic prompt');
  await leave();

  for (const [account, endpoint] of [
    ['operator-b', 'https://hub.test/graphql'],
    ['operator-a', 'https://other.test/graphql'],
  ] as const) {
    const other = open({ ...answers, MobileRemoteOperator: { me: { id: account } } }, '?new', endpoint);
    await vi.waitFor(() => { button('Project and access'); });
    button('Project and access').click();
    await vi.waitFor(() => { expect(other.some(({ operation }) => operation === 'MobileRemoteTargets')).toBe(true); });
    expect(other.some(({ operation }) => operation === 'MobileRemoteLaunch')).toBe(false);
    await leave();
  }

  answers['MobileRemoteLaunch'] = {
    agentThreadLaunch: { ...STARTED, launch, state: 'reconciling', binding: 'unavailable', cause: 'publication_timeout' },
  };
  const restored = open(answers, '?new');
  await resumeStart();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Checking whether the computer started the thread.'); });
  expect(restored).toContainEqual({ operation: 'MobileRemoteLaunch', variables: { launch } });
  expect(button('Start thread').disabled).toBe(true);
  expect(document.body.textContent).not.toContain('Retry same start');

  answers['MobileRemoteLaunch'] = {
    agentThreadLaunch: { ...STARTED, launch, binding: 'unavailable', cause: 'publication_timeout' },
  };
  button('Check start status').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('The computer started the thread.'); });
  expect(inputs(restored, 'MobileRemoteStart')).toEqual([]);
  expect(document.querySelector('a[href*="thread="]')).toBeNull();
  button('Start a different thread').click();
  await vi.waitFor(() => { expect(button('Start thread').disabled).toBe(true); });
  expect(document.querySelector('textarea')?.value).toBe('');
});

it('looks up an ambiguous command by its original ID when the thread reopens', async () => {
  const offer = { process: PROCESS, revision: 5, actions: ['prompt'], requests: [], stopTargets: [] };
  const answers: Record<string, unknown> = {
    ...conversation(offer),
    MobileRemotePrompt: { code: 'unreachable', message: 'The command response was lost.' },
  };
  const original = open(answers, `?thread=${THREAD}`);
  await vi.waitFor(() => { expect(document.querySelector('textarea')).not.toBeNull(); });
  fill('Follow-up payload kept in memory only');
  await vi.waitFor(() => { expect(button('Send follow-up').disabled).toBe(false); });
  button('Send follow-up').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('The command response was lost.'); });
  const [first] = inputs(original, 'MobileRemotePrompt');
  const { command } = first as { command: string };
  expect(Object.values(localStorage)).toEqual([command]);
  await leave();

  answers['MobileRemoteCommand'] = { agentThreadCommand: { command, state: 'delivered', cause: null } };
  const restored = open(answers, `?thread=${THREAD}`);
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Sent to the computer.'); });
  expect(restored).toContainEqual({ operation: 'MobileRemoteCommand', variables: { command } });
  expect(inputs(restored, 'MobileRemotePrompt')).toEqual([]);
  expect(button('Send follow-up').disabled).toBe(true);
  expect(document.querySelector('textarea')?.value).toBe('');
  expect(document.querySelector('button[aria-label="Session controls"]')).toBeNull();
});


it('resubmits an unknown start only after re-entry and uses its saved ID', async () => {
  const answers: Record<string, unknown> = {
    MobileThreadInbox: { agentThreads: { nodes: [], pageInfo: { hasNextPage: false } } },
    MobileRemoteTargets: { agentThreadStartTargets: [TARGET] },
    MobileRemoteStart: { code: 'unreachable', message: 'The response was lost.' },
  };
  const original = open(answers, '?new');
  await vi.waitFor(() => { button('Project and access'); });
  button('Project and access').click();
  await vi.waitFor(() => { expect(document.querySelector('.targets')?.textContent).toContain(TARGET.folder); });
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  select(0, 1);
  flushSync();
  button('Done').click();
  fill('Rebuild the fixtures');
  await vi.waitFor(() => { expect(button('Start thread').disabled).toBe(false); });
  button('Start thread').click();
  await vi.waitFor(() => { button('Retry same start'); });
  const [first] = inputs(original, 'MobileRemoteStart');
  const { launch } = first as { launch: string };
  await leave();

  answers['MobileRemoteLaunch'] = { code: 'INTERNAL', reason: 'LAUNCH_UNKNOWN', message: 'Unknown.' };
  answers['MobileRemoteStart'] = { startAgentThread: { ...STARTED, launch } };
  const restored = open(answers, '?new');
  await resumeStart();
  button('Project and access').click();
  await vi.waitFor(() => { expect(document.querySelector('.targets')?.textContent).toContain(TARGET.folder); });
  expect(restored).toContainEqual({ operation: 'MobileRemoteLaunch', variables: { launch } });
  expect(inputs(restored, 'MobileRemoteStart')).toEqual([]);
  expect(button('Resubmit start').disabled).toBe(true);
  expect(document.querySelector('textarea')?.value).toBe('');
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  select(0, 1);
  flushSync();
  button('Done').click();
  fill('Rebuild the fixtures');
  await vi.waitFor(() => { expect(button('Resubmit start').disabled).toBe(false); });
  button('Resubmit start').click();
  await vi.waitFor(() => { expect(inputs(restored, 'MobileRemoteStart')).toEqual([first]); });
});

it('rechecks the holder offer before resubmitting an unknown follow-up under the original ID', async () => {
  const offer = { process: PROCESS, revision: 5, actions: ['prompt'], requests: [], stopTargets: [] };
  const answers: Record<string, unknown> = {
    ...conversation(offer),
    MobileRemotePrompt: { code: 'unreachable', message: 'The command response was lost.' },
  };
  const original = open(answers, `?thread=${THREAD}`);
  await vi.waitFor(() => { expect(document.querySelector('textarea')).not.toBeNull(); });
  fill('Compare fixture counts');
  await vi.waitFor(() => { expect(button('Send follow-up').disabled).toBe(false); });
  button('Send follow-up').click();
  await vi.waitFor(() => { button('Retry same follow-up'); });
  const [first] = inputs(original, 'MobileRemotePrompt');
  const { command } = first as { command: string };
  await leave();

  answers['MobileRemoteCommand'] = { code: 'INTERNAL', reason: 'COMMAND_UNKNOWN', message: 'Unknown.' };
  answers['MobileRemotePrompt'] = { sendAgentThreadPrompt: { command, state: 'waiting', cause: null } };
  const restored = open(answers, `?thread=${THREAD}`);
  await vi.waitFor(() => { expect(document.body.textContent).toContain('use its original request ID'); });
  expect(inputs(restored, 'MobileRemotePrompt')).toEqual([]);
  fill('Compare fixture counts');
  await vi.waitFor(() => { expect(button('Send follow-up').disabled).toBe(false); });
  answers['MobileRemoteControl'] = { agentThreadControl: { thread: THREAD, offer: null } };
  button('Send follow-up').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('no longer offers this action'); });
  expect(inputs(restored, 'MobileRemotePrompt')).toEqual([]);
  expect(Object.values(localStorage)).toEqual([command]);

  answers['MobileRemoteControl'] = { agentThreadControl: { thread: THREAD, offer } };
  button('Check follow-up status').click();
  await vi.waitFor(() => { expect(button('Send follow-up').disabled).toBe(false); });
  button('Send follow-up').click();
  await vi.waitFor(() => { expect(inputs(restored, 'MobileRemotePrompt')).toEqual([first]); });
});

it('filters projects across computers and clears elevated access when switching targets', async () => {
  open({ MobileRemoteTargets: { agentThreadStartTargets: [TARGET, { ...TARGET, device: 'studio', folder: '/other/site' }] } }, '?new');
  await vi.waitFor(() => { button('Choose project'); });
  button('Choose project').click();
  await vi.waitFor(() => { expect(document.querySelectorAll('.targets button')).toHaveLength(2); });
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  select(0, 3);
  flushSync();
  expect(document.body.textContent).toContain('without asking');
  const search = document.querySelector<HTMLInputElement>('.setup-fields input');
  if (!search) throw new Error('Missing project search');
  search.value = 'studio site codex';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect(document.querySelectorAll('.targets button')).toHaveLength(1);
  document.querySelector<HTMLButtonElement>('.targets button')?.click();
  flushSync();
  expect(document.querySelector('select')?.value).toBe('');
  expect(button('Done').disabled).toBe(true);
});
