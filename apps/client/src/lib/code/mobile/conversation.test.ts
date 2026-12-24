// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import MobileCode from './MobileCode.svelte';
import { createConversation } from './transcript.svelte';

let hub: Hub;
let app: ReturnType<typeof mount> | undefined;
vi.mock('$app/state', () => ({ page: { url: new URL('https://hub.test/code?thread=thread-a') } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  localStorage.clear();
  vi.restoreAllMocks();
});

it('keeps the draft visible but cannot send while the computer withdraws its prompt offer', async () => {
  const offer = { process: 'process-a', revision: 1, actions: ['prompt'], requests: [], stopTargets: [] };
  const answers: Record<string, unknown> = {
    MobileRemoteOperator: { me: { id: 'operator-a' } },
    MobileThreadSnapshot: { agentThread: {
      summary: { id: 'thread-a', deviceId: 'device-a', program: 'codex', state: 'idle', title: 'Checkout', repository: null },
      entries: [], lastSequence: '0',
    } },
    MobileRemoteControl: { agentThreadControl: { thread: 'thread-a', offer } },
  };
  const fake = fakeHub(answers);
  hub = fake.hub;
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body });
  await vi.waitFor(() => expect(document.querySelector('textarea')).not.toBeNull());
  const field = document.querySelector('textarea');
  if (field === null) throw new Error('Missing composer');
  field.value = 'Keep this draft while the computer reconnects';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(false));
  answers['MobileRemoteControl'] = { agentThreadControl: { thread: 'thread-a', offer: null } };
  window.dispatchEvent(new Event('online'));
  await vi.waitFor(() => expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(true));
  expect(document.querySelector('textarea')?.value).toBe(field.value);
  expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(true);
  expect(fake.requests.filter(({ operation }) => operation === 'MobileRemotePrompt')).toHaveLength(0);
  answers['MobileRemoteControl'] = { agentThreadControl: { thread: 'thread-a', offer } };
  window.dispatchEvent(new Event('online'));
  await vi.waitFor(() => expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(false));
  expect(document.querySelector('textarea')?.value).toBe(field.value);
});

// THR-295: the phone reads the bot draft of a turn from the result of its tool call, as the desktop does.
const DRAFT = (name: string) => JSON.stringify({ draft: { name, instructions: 'Fix the failing tests.' }, missing: ['repository'] });
const said = (sequence: number, event: Record<string, unknown>) => ({ sequence: String(sequence), content: { change: 'said', event } });
const draftCall = (sequence: number, id: string, name = 'mcp__anima__anima_bot_draft', input = '{}') => said(sequence, { kind: 'tool_call', id, name, input });
const draftResult = (sequence: number, id: string, output: string, failed = false) => said(sequence, { kind: 'tool_output', id, output, failed });
const DRAFT_TURN = [
  { sequence: '1', content: { change: 'prompt', text: 'Make a bot that fixes the tests each night' } },
  draftCall(2, 'c1'), draftResult(3, 'c1', DRAFT('Nightly')),
  draftCall(4, 'c2'), draftResult(5, 'c2', DRAFT('nightly-tests')),
  said(6, { kind: 'message', text: 'The draft is ready: choose the repository in the form.' }),
  said(7, { kind: 'turn_ended', outcome: 'completed' }),
];

it('a phone thread shows the newest bot draft of a turn, after its reply', () => {
  const conversation = createConversation();
  DRAFT_TURN.slice(0, 5).forEach((entry) => { conversation.append(entry); });
  expect(conversation.messages.map((message) => message.role)).toEqual(['you', 'bot_draft']);
  DRAFT_TURN.slice(5).forEach((entry) => { conversation.append(entry); });
  const [, reply, card] = conversation.messages;
  expect(conversation.messages.map((message) => message.role)).toEqual(['you', 'agent', 'bot_draft']);
  expect(reply?.role === 'agent' && reply.text).toContain('The draft is ready');
  expect(card?.role === 'bot_draft' && card.seed.name).toBe('nightly-tests');
});

it('a draft that failed or cannot be read shows no card; a Codex call named mcp shows one', () => {
  const conversation = createConversation();
  [draftCall(1, 'c1'), draftResult(2, 'c1', DRAFT('nightly-tests'), true), draftCall(3, 'c2'), draftResult(4, 'c2', '{"draft":')].forEach((entry) => { conversation.append(entry); });
  expect(conversation.messages).toEqual([]);
  [draftCall(5, 'c3', 'mcp', 'anima anima_bot_draft'), draftResult(6, 'c3', DRAFT('codex-tests')), said(7, { kind: 'turn_ended', outcome: 'completed' })].forEach((entry) => { conversation.append(entry); });
  const [card] = conversation.messages;
  expect(card?.role === 'bot_draft' && card.seed.name).toBe('codex-tests');
});

it('the phone draws the card of the draft under the reply of the thread', async () => {
  const answers: Record<string, unknown> = {
    MobileRemoteOperator: { me: { id: 'operator-a' } },
    MobileThreadSnapshot: { agentThread: {
      summary: { id: 'thread-a', deviceId: 'device-a', program: 'claude_code', state: 'idle', title: 'Nightly tests', repository: null },
      entries: DRAFT_TURN, lastSequence: '7',
    } },
    MobileRemoteControl: { agentThreadControl: { thread: 'thread-a', offer: null } },
  };
  hub = fakeHub(answers).hub;
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body });
  await vi.waitFor(() => expect(document.querySelector('[aria-label="Bot draft"]')?.textContent).toContain('nightly-tests'));
  const reply = [...document.querySelectorAll('li')].find((each) => each.textContent.includes('The draft is ready'));
  expect(reply?.compareDocumentPosition(document.querySelector('[aria-label="Bot draft"]') as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
});
