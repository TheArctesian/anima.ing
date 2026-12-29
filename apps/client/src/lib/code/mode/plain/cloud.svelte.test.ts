// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import Conversation from './Conversation.svelte';
import { PlainConversation } from './chat.svelte';
import { cloudModel, modelName } from './cloud';
import { writeChat } from './record';

const calls = vi.hoisted(() => ({
  cancelChat: vi.fn(async () => undefined),
  listChatModels: vi.fn(async (): Promise<unknown> => ({ data: [{ id: 'local' }] })),
  listChatAccounts: vi.fn(async (): Promise<unknown> => ({ data: [{ id: '@claude/opus', context: 200_000, capabilities: ['vision'] }] })),
  sendChat: vi.fn<(request: unknown, receive: (text: string) => void, progress: (stage: string) => void) => Promise<void>>(async (_request, receive) => { receive('Reply'); }),
}));
vi.mock('$lib/desktop/model-chat', () => calls);
const origin = 'https://local.example.test';

beforeEach(() => {
  window.matchMedia = (media: string) => ({ media, matches: false, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
});

afterEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
});

async function loaded(): Promise<PlainConversation> {
  const chat = new PlainConversation(origin, null);
  await chat.loadModels();
  chat.draft = 'Hello';
  return chat;
}

it('names a cloud model and its provider from the id alone', () => {
  expect(cloudModel('@claude/opus')).toMatchObject({ name: 'Claude Opus', provider: 'Anthropic' });
  expect(cloudModel('@chatgpt/gpt-6.1-terra')).toMatchObject({ name: 'GPT-6.1 Terra', provider: 'OpenAI' });
  expect(modelName('@chatgpt/other-model')).toBe('other-model');
  expect(modelName('@ollama/lab/qwen')).toBe('@ollama/lab/qwen');
});

it('asks again when the messages go to a second provider', async () => {
  calls.listChatAccounts.mockResolvedValueOnce({ data: [{ id: '@claude/opus' }, { id: '@chatgpt/gpt-6-sol' }] });
  const chat = await loaded();
  chat.selectModel('@claude/opus');
  await chat.ask();
  await chat.confirmShare();
  chat.draft = 'And you?';
  chat.selectModel('@chatgpt/gpt-6-sol');
  await chat.ask();
  expect(calls.sendChat).toHaveBeenCalledTimes(1);
  expect(chat.sharing).toBe('@chatgpt/gpt-6-sol');
  await chat.confirmShare();
  expect(calls.sendChat).toHaveBeenCalledTimes(2);
});

it('names the program to sign in to when the chosen model is gone', async () => {
  const chat = new PlainConversation(origin, null);
  await chat.loadModels('@chatgpt/gpt-6-sol');
  expect(chat.listProblem).toContain('Codex is signed in');
  expect(chat.model).toBe('');
});

it('lists the cloud in a group of its own and keeps a local model as the default', async () => {
  calls.listChatAccounts.mockResolvedValueOnce({ data: [{ id: '@claude/opus' }, { id: '@chatgpt/gpt-6-sol' }] });
  const chat = await loaded();
  expect(chat.model).toBe('local');
  expect(chat.catalogue.providers.map(({ id, icon }) => [id, icon])).toEqual([['local', 'laptop'], ['cloud', 'cloud']]);
  expect(chat.catalogue.models.map(({ provider, label, icon }) => [provider, label, icon])).toEqual([
    ['local', 'local', undefined], ['cloud', 'Claude Opus', 'claude'], ['cloud', 'GPT-6 Sol', 'openai'],
  ]);
});

it('never chooses a cloud model by itself, and local trouble does not stop a chosen one', async () => {
  calls.listChatModels.mockRejectedValueOnce('The hub does not answer.');
  const chat = await loaded();
  expect(chat.model).toBe('');
  expect(chat.listProblem).toContain('hub');
  chat.selectModel('@claude/opus');
  expect(chat.listProblem).toBe('');
  expect(chat.canSend).toBe(true);
});

it('does not hold back the local models for a slow check of the sign-ins, and adds the cloud when it answers', async () => {
  vi.useFakeTimers();
  try {
    const answer = Promise.withResolvers<unknown>();
    calls.listChatAccounts.mockReturnValueOnce(answer.promise);
    const chat = new PlainConversation(origin, null);
    const loading = chat.loadModels();
    await vi.advanceTimersByTimeAsync(1000);
    await loading;
    chat.draft = 'Hello';
    expect(chat.canSend).toBe(true);
    expect(chat.models).toEqual(['local']);
    answer.resolve({ data: [{ id: '@claude/opus' }] });
    await vi.advanceTimersByTimeAsync(0);
    expect(chat.models).toEqual(['local', '@claude/opus']);
    expect(chat.model).toBe('local');
  } finally {
    vi.useRealTimers();
  }
});

it('waits for the check of the sign-ins when the chat needs a cloud model', async () => {
  vi.useFakeTimers();
  try {
    const answer = Promise.withResolvers<unknown>();
    calls.listChatAccounts.mockReturnValueOnce(answer.promise);
    const chat = new PlainConversation(origin, null);
    const loading = chat.loadModels('@claude/opus');
    await vi.advanceTimersByTimeAsync(5000);
    expect(chat.listing).toBe(true);
    answer.resolve({ data: [{ id: '@claude/opus' }] });
    await loading;
    expect(chat.model).toBe('@claude/opus');
  } finally {
    vi.useRealTimers();
  }
});

it('sends nothing to the cloud before the person agrees, asks once in a conversation, and leaves the temperature out', async () => {
  const chat = await loaded();
  chat.temperature = 0.4;
  chat.selectModel('@claude/opus');
  await chat.ask();
  expect(calls.sendChat).not.toHaveBeenCalled();
  expect(chat.sharing).toBe('@claude/opus');
  await chat.confirmShare();
  expect(calls.sendChat.mock.calls[0]?.[0]).toMatchObject({ model: '@claude/opus' });
  expect(calls.sendChat.mock.calls[0]?.[0]).not.toHaveProperty('temperature');
  chat.draft = 'Again';
  await chat.ask();
  expect(calls.sendChat).toHaveBeenCalledTimes(2);
});

it('keeps the draft and says what to do when the plan has no room', async () => {
  const chat = await loaded();
  chat.selectModel('@claude/opus');
  calls.sendChat.mockImplementationOnce(async (_request, _receive, progress) => {
    progress('account_limit');
    throw new Error('Claude could not answer.');
  });
  await chat.ask();
  await chat.confirmShare();
  expect(chat.draft).toBe('Hello');
  expect(chat.messageProblem).toContain('limit');
});

it('leaves a reader who scrolled up in place when they cancel the question', async () => {
  const key = 'reader';
  writeChat(key, null, { draft: 'Hello', turns: [{ id: 'one', model: 'local', prompt: 'Hi', answer: 'Hello.' }] });
  const app = mount(Conversation, { target: document.body, props: { origin, key, selection: { model: '@claude/opus' } } });
  const button = (name: string) => [...document.querySelectorAll('button')].find((node) => (node.getAttribute('aria-label') ?? node.textContent.trim()) === name);
  try {
    await vi.waitFor(() => { expect(button('Send')?.getAttribute('aria-disabled')).toBe('false'); });
    const lane = document.querySelector('.scroller') ?? expect.fail('Missing thread');
    Object.defineProperties(lane, { scrollHeight: { value: 2000 }, clientHeight: { value: 500 } });
    lane.scrollTop = 100;
    lane.dispatchEvent(new Event('scroll'));
    flushSync();
    expect(button('Scroll to end')).toBeDefined();
    button('Send')?.click();
    flushSync();
    button('Cancel')?.click();
    flushSync();
    expect(calls.sendChat).not.toHaveBeenCalled();
    expect(button('Scroll to end')?.inert).toBeFalsy();
    expect(lane.scrollTop).toBe(100);
  } finally {
    await unmount(app);
  }
});

it('labels the conversation and says before the first message where it goes', async () => {
  const key = 'cloud';
  writeChat(key, null, { draft: 'Hello', turns: [] });
  const app = mount(Conversation, { target: document.body, props: { origin, key, selection: { model: '@claude/opus' } } });
  const press = (name: string): void => {
    const button = [...document.querySelectorAll('button')].find((node) => (node.getAttribute('aria-label') ?? node.textContent.trim()) === name);
    if (!button) expect.fail('Missing ' + name);
    button.click();
    flushSync();
  };
  try {
    await vi.waitFor(() => { expect(document.querySelector('[aria-label="Model, Claude Opus"]')).toBeTruthy(); });
    expect(document.querySelector('[data-code-band]')?.textContent).toContain('Cloud · Anthropic');
    press('Send');
    expect(document.body.textContent).toContain('go to Anthropic');
    expect(calls.sendChat).not.toHaveBeenCalled();
    press('Send to Anthropic');
    await vi.waitFor(() => { expect(document.querySelector('.facts')?.textContent).toContain('Claude Opus · Cloud · Anthropic'); });
  } finally {
    await unmount(app);
  }
});
