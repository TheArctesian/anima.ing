// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { Hub } from '$lib/hub/hub';
import type { ControlOffer, ThreadSummary } from './api';
import MobileCode from './MobileCode.svelte';
import { dockShelves, phoneParts, sessionGroups } from './order';
import { threadPlace } from '../inbox/nodes/place';
import { choiceAnswer, stillOffered } from './remote/choice';
import { threadTitle } from './transcript.svelte';
import { button } from './remote/write.fixture';

beforeEach(installAnimations);

const NOW = new Date('2026-12-07T12:00:00Z');
const REQUEST = '6d1c3f0e-8a42-4b6e-9a43-2d0f6c1b7e55';
const QUESTION = { request: REQUEST, text: 'Push fix/812-login?', choices: ['Push only', 'Push and mark ready'] };

function summary(id: string, state: string, activityAt: string, question: ThreadSummary['question'] = null): ThreadSummary {
  return { id, deviceId: 'device-a', onHub: false, program: 'claude_code', state, title: id, activityAt, repository: null, question };
}

function offer(change: Partial<ControlOffer> = {}): ControlOffer {
  return {
    process: 'process-a', revision: 3, actions: ['answer'], stopTargets: [],
    requests: [{
      kind: 'question', id: REQUEST, subject: '', details: null, decisions: null, rules: null,
      questions: [{ key: 'push', text: QUESTION.text, many: false, freeText: false,
        choices: [{ id: 'c0', label: 'Push only' }, { id: 'c1', label: 'Push and mark ready' }] }],
    }],
    ...change,
  };
}

describe('the order of the Code tab (TH185)', () => {
  it('puts the threads that need you first, then the other active ones, and docks Working and Settled', () => {
    const parts = phoneParts([
      summary('idle', 'idle', '2026-12-07T11:00:00Z'),
      summary('asks-old', 'needs_you', '2026-12-07T10:00:00Z'),
      summary('works', 'working', '2026-12-07T11:30:00Z'),
      summary('asks-new', 'needs_you', '2026-12-07T11:50:00Z', QUESTION),
      summary('quiet', 'stopped', '2026-11-01T00:00:00Z'),
    ], NOW);
    expect(parts.needing.map(({ id }) => id)).toEqual(['asks-new', 'asks-old']);
    expect(parts.active.map(({ id }) => id)).toEqual(['idle']);
    expect(parts.working.map(({ id }) => id)).toEqual(['works']);
    expect(parts.settled.map(({ id }) => id)).toEqual(['quiet']);
    expect(dockShelves(parts)).toEqual(['working', 'settled']);
  });

  it('keeps Settled in the dock when it is empty and leaves out an empty Working', () => {
    expect(dockShelves(phoneParts([summary('idle', 'idle', '2026-12-07T11:00:00Z')], NOW))).toEqual(['settled']);
  });

  it('never settles a thread that waits for you, however old', () => {
    const parts = phoneParts([summary('asks', 'needs_you', '2026-10-01T00:00:00Z')], NOW);
    expect(parts.needing).toHaveLength(1);
    expect(parts.settled).toHaveLength(0);
  });
});

describe('a choice tapped in a row (TH185, R-429)', () => {
  it('names the process, the revision, the request and the ID of the one matching choice', () => {
    const chosen = choiceAnswer(offer(), REQUEST, 'Push and mark ready');
    expect(chosen).toEqual({ ok: true, value: {
      process: 'process-a', revision: 3, request: REQUEST,
      answer: { kind: 'question', answers: [{ key: 'push', values: [{ kind: 'choice', id: 'c1' }] }] },
    } });
  });

  it('sends nothing when the offer no longer holds the request or the label', () => {
    expect(choiceAnswer(null, REQUEST, 'Push only').ok).toBe(false);
    expect(choiceAnswer(offer({ actions: [] }), REQUEST, 'Push only').ok).toBe(false);
    expect(choiceAnswer(offer(), 'another-request', 'Push only').ok).toBe(false);
    expect(choiceAnswer(offer(), REQUEST, 'Force push').ok).toBe(false);
    const requests = offer().requests.map((request) => ({
      ...request, questions: request.questions?.map((question) => ({ ...question, many: true })) ?? null,
    }));
    expect(choiceAnswer(offer({ requests }), REQUEST, 'Push only').ok).toBe(false);
  });

  it('lets a retry go only to the same process and revision', () => {
    const chosen = choiceAnswer(offer(), REQUEST, 'Push only');
    if (!chosen.ok) throw new Error(chosen.reason);
    expect(stillOffered(offer(), chosen.value)).toBe(true);
    expect(stillOffered(offer({ revision: 4 }), chosen.value)).toBe(false);
    expect(stillOffered(offer({ requests: [] }), chosen.value)).toBe(false);
  });
});

let url: URL;
let hub: Hub;
let app: ReturnType<typeof mount> | undefined;
vi.mock('$app/state', () => ({ page: { get url() { return url; } } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  localStorage.clear();
  vi.restoreAllMocks();
});

function open(answers: Record<string, unknown>) {
  url = new URL('https://hub.test/code');
  const mock = fakeHub(answers);
  hub = mock.hub;
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body });
  return mock.requests;
}

describe('the question in its row (TH185)', () => {
  const inbox = { agentThreads: {
    nodes: [summary('thread-a', 'needs_you', '2026-12-07T11:50:00Z', QUESTION)],
    pageInfo: { hasNextPage: false, endCursor: null },
  } };

  it('answers the tapped choice through answerAgentThreadRequest with the live offer', async () => {
    const requests = open({
      MobileRemoteOperator: { me: { id: 'operator-a' } },
      MobileThreadInbox: inbox,
      MobileRemoteControl: { agentThreadControl: { thread: 'thread-a', offer: offer() } },
      MobileRemoteAnswer: { answerAgentThreadRequest: { command: 'command-a', state: 'recorded', cause: null } },
    });
    await vi.waitFor(() => { expect(document.body.textContent).toContain('Needs you'); });
    expect(document.body.textContent).toContain(QUESTION.text);
    await vi.waitFor(() => { expect(button('Push and mark ready').disabled).toBe(false); });
    button('Push and mark ready').click();
    flushSync();
    await vi.waitFor(() => { expect(requests.some(({ operation }) => operation === 'MobileRemoteAnswer')).toBe(true); });
    const sent = requests.find(({ operation }) => operation === 'MobileRemoteAnswer')?.variables['input'];
    expect(sent).toMatchObject({
      thread: 'thread-a', process: 'process-a', revision: 3, request: REQUEST,
      answer: { kind: 'question', answers: [{ key: 'push', values: [{ kind: 'choice', id: 'c1' }] }] },
    });
  });

  it('shows the question with no buttons while no person is signed in', async () => {
    const requests = open({ MobileRemoteOperator: { me: null }, MobileThreadInbox: inbox });
    await vi.waitFor(() => { expect(document.body.textContent).toContain(QUESTION.text); });
    expect(() => button('Push only')).toThrow();
    expect(requests.some(({ operation }) => operation === 'MobileRemoteAnswer')).toBe(false);
  });
});

describe('R-778: where a thread runs', () => {
  const machines = new Map([['n1', 'build box']]);
  it('names the hub for a run of a bot on the hub, and the node for each other thread', () => {
    expect(threadPlace({ deviceId: null, onHub: true }, machines)).toBe('On the hub');
    expect(threadPlace({ deviceId: 'n1', onHub: false }, machines)).toBe('build box');
    expect(threadPlace({ deviceId: 'n2', onHub: false }, machines)).toBe('Connected computer');
  });
});

it('searches older pages without losing the query or duplicating matching rows', async () => {
  const page = { nodes: [summary('recent', 'working', NOW.toISOString())], pageInfo: { hasNextPage: true, endCursor: 'older' } };
  const requests = open({ MobileThreadInbox: { agentThreads: page }, MobileRemoteOperator: { me: null } });
  await vi.waitFor(() => { button('Load more threads'); });
  button('Find a conversation').click();
  flushSync();
  const search = document.querySelector<HTMLInputElement>('input[type="search"]');
  if (!search) throw new Error('Missing search field');
  search.value = 'checkout';
  search.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  const older = summary('Checkout', 'working', NOW.toISOString());
  page.nodes = [older];
  page.pageInfo.hasNextPage = false;
  button('Search all older conversations').click();
  await vi.waitFor(() => { expect(document.body.textContent).toContain('Checkout'); });
  expect(search.value).toBe('checkout');
  expect(requests.some((request) => request.variables['after'] === 'older')).toBe(true);
});

it('distinguishes unnamed conversations without replacing an existing title', () => {
  const thread = summary('Named', 'stopped', NOW.toISOString());
  expect(threadTitle(thread)).toBe('Named');
  const unnamed = { ...thread, title: '  ' };
  expect(threadTitle(unnamed)).toContain('Claude Code');
  expect(threadTitle({ ...unnamed, activityAt: '2026-12-07T13:01:00Z' })).not.toBe(threadTitle(unnamed));
  expect(threadTitle({ ...unnamed, repository: 'storefront' })).toContain('storefront');
});

it('folds only consecutive unnamed stops from the same computer and minute', () => {
  const a = { ...summary('a', 'stopped', NOW.toISOString()), title: '' };
  const b = { ...a, id: 'b', title: 'Untitled thread' };
  const others = [{ ...a, deviceId: 'other' }, { ...a, title: 'Named' }, { ...a, state: 'needs_you' },
    { ...a, activityAt: new Date(NOW.getTime() - 60000).toISOString() }];
  const groups = sessionGroups([a, b, ...others, a]);
  expect(groups.map(group => group.items.length)).toEqual([2, 1, 1, 1, 1, 1]);
});
