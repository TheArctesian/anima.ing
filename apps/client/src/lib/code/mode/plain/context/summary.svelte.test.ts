// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { PlainConversation } from '../chat.svelte';
import type { send } from '../native';
import { bytes } from './budget';

const calls = vi.hoisted(() => ({
  cancelChat: vi.fn(async () => undefined),
  listChatModels: vi.fn(async () => ({ data: [{ id: 'local', context: 2048 }, { id: 'other', context: 2048 }] })),
  sendChat: vi.fn<typeof send>(),
}));
vi.mock('$lib/desktop/model-chat', () => calls);
afterEach(() => vi.resetAllMocks());

async function longChat() {
  const chat = new PlainConversation('https://local.example.test', null);
  await chat.loadModels();
  chat.turns = [
    { id: '1', model: 'local', prompt: 'start', answer: '💻'.repeat(1200) + 'end' },
    { id: '2', model: 'local', prompt: 'recent question', answer: 'recent reply' },
  ];
  chat.draft = 'continue';
  chat.files.items = [{ name: 'document.txt', size: 10, text: 'attachment' }];
  return chat;
}

it('uses the selected model after consent, reviews a bounded summary and preserves the complete transcript', async () => {
  const chat = await longChat();
  const original = chat.turns;
  chat.selectModel('other');
  chat.system = 'Be concise';
  calls.sendChat.mockImplementation(async (_, receive) => receive('context'));
  await chat.ask();
  expect(calls.sendChat).not.toHaveBeenCalled();
  const request = chat.confirmShare();
  await vi.waitFor(() => expect(chat.summary.review?.text).toBe('context'));
  const chunks = calls.sendChat.mock.calls.map(([input]) => {
    expect(input.model).toBe('other');
    const text = input.messages[0]?.content ?? '';
    expect(bytes(text)).toBeLessThan(3072);
    expect(text).not.toMatch(/attachment|recent|continue|Be concise|�/u);
    return text.split('Next transcript fragment: ')[1];
  });
  expect(chunks.join('')).toBe('\nUser: start\nAssistant: ' + original[0]?.answer);
  calls.sendChat.mockImplementationOnce(async (_, receive) => receive('new answer'));
  chat.summary.decide(true);
  await request;
  expect(calls.sendChat.mock.calls.at(-1)?.[0].messages.map(({ content }) => content)).toEqual([
    'Be concise', expect.stringContaining('Recap'), 'context', 'recent question', 'recent reply', expect.stringContaining('attachment'),
  ]);
  expect(chat.turns.slice(0, 2)).toEqual(original);
  expect(chat.turns.at(-1)?.answer).toBe('new answer');
  chat.draft = 'again';
  await chat.ask();
  expect(calls.sendChat).toHaveBeenCalledTimes(chunks.length + 2);
  chat.close();
});

it('stops a summary in flight and ignores late fragments', async () => {
  const chat = await longChat();
  const pending = Promise.withResolvers<undefined>();
  calls.sendChat.mockReturnValue(pending.promise);
  const request = chat.ask();
  expect(chat.progress).toContain('Summarizing');
  await chat.stop();
  expect(calls.cancelChat).toHaveBeenCalledWith(calls.sendChat.mock.calls[0]?.[0].requestId);
  calls.sendChat.mock.calls[0]?.[1]('late fragment');
  pending.resolve(undefined);
  await request;
  expect(chat.draft).toBe('continue');
  expect(chat.files.items).toHaveLength(1);
  expect(chat.summary.review).toBeNull();
  expect(calls.sendChat).toHaveBeenCalledTimes(1);
  chat.close();
});

it.each(['', 'x'.repeat(900)])('rejects empty and oversized summaries without submitting the draft %#', async (output) => {
  const chat = await longChat();
  calls.sendChat.mockImplementation(async (_, receive) => receive(output));
  await chat.ask();
  expect(chat.messageProblem).toContain('Could not summarize');
  expect(chat.draft).toBe('continue');
  expect(chat.turns).toHaveLength(2);
  expect(calls.sendChat).toHaveBeenCalledTimes(1);
  chat.close();
});

it('refuses to clip an oversized draft, even when the previous exchanges could be summarized', async () => {
  const chat = await longChat();
  chat.draft = 'x'.repeat(3000);
  await chat.ask();
  expect(chat.plan.problem).toContain('context budget');
  expect(calls.sendChat).not.toHaveBeenCalled();
  chat.close();
});
