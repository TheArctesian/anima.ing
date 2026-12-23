// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import Conversation from './Conversation.svelte';
import { PlainConversation } from './chat.svelte';
import { chatKey, MAX_ANSWER, MAX_TURNS, readChat, writeChat } from './record';

interface Request {
  origin: string;
  model: string;
  messages: unknown;
  requestId: string;
}

const calls = vi.hoisted(() => ({
  listChatModels: vi.fn<(origin: string) => Promise<unknown>>(),
  sendChat: vi.fn<(input: Request, receive: (fragment: string) => void, progress: (stage: string) => void) => Promise<unknown>>(),
  cancelChat: vi.fn<(id: string) => Promise<void>>(),
}));
vi.mock('$lib/desktop/model-chat', () => calls);

const LOCAL = 'https://local.example.test';
let app: ReturnType<typeof mount> | undefined;
beforeEach(() => {
  window.matchMedia = (query: string) => ({ matches: false, media: query, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
  localStorage.clear();
  vi.resetAllMocks();
});
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function mountAt(origin: string, account = 'operator-one', discover?: () => Promise<{ id: string }[]>): void {
  app = mount(Conversation, { target: document.body, props: { origin, discover, key: chatKey(origin, account) } });
  flushSync();
}

function editor(): HTMLElement {
  return document.querySelector<HTMLElement>('[role="textbox"]') ?? expect.fail('Missing draft editor');
}

function draft(): string {
  return [...editor().children].map((line) => line.textContent).join('\n');
}

function type(text: string): void {
  const box = editor();
  box.focus();
  box.dispatchEvent(new InputEvent('beforeinput', { inputType: 'insertText', data: text, bubbles: true, cancelable: true }));
  flushSync();
}

function button(name: string): HTMLButtonElement {
  return [...document.querySelectorAll('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent.trim()) === name) ?? expect.fail(`Missing ${name}`);
}

function picker(): HTMLButtonElement {
  return document.querySelector<HTMLButtonElement>('button[aria-label^="Model, "]') ?? expect.fail('Missing picker');
}

function alert(): string {
  return document.querySelector('[role="alert"]')?.textContent ?? '';
}

function sending(): { input: Request; receive: (fragment: string) => void } {
  const [input, receive] = calls.sendChat.mock.calls.at(-1) ?? expect.fail('No request pending');
  return { input, receive };
}

it('shows preparation outside the response and only explains known refusals', async () => {
  const reply = Promise.withResolvers<unknown>();
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'local' }] });
  calls.sendChat.mockReturnValue(reply.promise);
  mountAt(LOCAL);
  await vi.waitFor(() => expect(picker().getAttribute('aria-label')).toBe('Model, local'));
  type('Try the local model');
  button('Send').click();
  await vi.waitFor(() => expect(calls.sendChat.mock.calls).toHaveLength(1));
  const progress = calls.sendChat.mock.calls[0]?.[2] ?? expect.fail('No status channel');
  progress('load');
  flushSync();
  expect(document.querySelector('[role="status"]')?.textContent).toContain('first start');
  progress('validate');
  flushSync();
  expect(document.body.textContent).toContain('test request');
  progress('rustingstrata');
  flushSync();
  expect(document.querySelector('[role="status"]')?.textContent).toContain('RustingStrata');
  progress('unrecognized private error');
  flushSync();
  expect(document.body.textContent).not.toContain('private error');
  progress('does_not_fit');
  reply.reject(new Error('private transport text'));
  await vi.waitFor(() => expect(alert()).toContain('memory budget'));
  expect(alert()).not.toContain('private transport text');
  expect(draft()).toBe('Try the local model');
});

it('keeps a cancelled or failed prompt and discards its fragments before the next reply', async () => {
  const first = Promise.withResolvers<unknown>();
  const second = Promise.withResolvers<unknown>();
  const third = Promise.withResolvers<unknown>();
  const pending = [first, second, third];
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'local-first', runtime: 'Ollama', loaded: true }, { id: 'local-second' }] });
  calls.cancelChat.mockResolvedValue(undefined);
  calls.sendChat.mockImplementation(() => pending.shift()?.promise ?? Promise.reject(new Error('Unexpected send')));
  mountAt(LOCAL);
  await vi.waitFor(() => expect(picker().getAttribute('aria-label')).toBe('Model, local-first'));
  picker().click();
  await vi.waitFor(() => expect(document.querySelectorAll('[role="option"]')).toHaveLength(2));
  expect(document.querySelector('[aria-label="Local model"]')?.textContent).toContain('Ollama · Loaded');
  expect(document.body.textContent).not.toContain('Use in Codex');
  const field = document.querySelector('[role="combobox"]') ?? expect.fail('Missing search');
  for (const key of ['ArrowDown', 'Enter']) {
    field.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
    flushSync();
  }
  await vi.waitFor(() => expect(picker().getAttribute('aria-label')).toBe('Model, local-second'));
  type('First line\nSecond line');
  button('Send').click();
  await vi.waitFor(() => expect(calls.sendChat.mock.calls).toHaveLength(1));
  const initial = sending();
  expect(initial.input).toMatchObject({ origin: LOCAL, model: 'local-second', messages: [{ role: 'user', content: expect.stringMatching(/^Answer in Markdown.*OpenUI.*User request:\nFirst line\nSecond line$/s) }] });
  initial.receive('Partial answer');
  await vi.waitFor(() => expect(document.body.textContent).toContain('Partial answer'));

  button('Stop generation').click();
  flushSync();
  expect(calls.cancelChat.mock.calls).toEqual([[initial.input.requestId]]);
  expect(draft()).toBe('First line\nSecond line');
  initial.receive('Late output');
  calls.sendChat.mock.calls[0]?.[2]('load');
  first.resolve(undefined);
  await vi.waitFor(() => expect(button('Send').getAttribute('aria-disabled')).toBe('false'));
  expect(document.body.textContent).not.toContain('Partial answer');
  expect(document.body.textContent).not.toContain('Late output');

  button('Send').click();
  await vi.waitFor(() => expect(calls.sendChat.mock.calls).toHaveLength(2));
  const accepted = sending();
  expect(accepted.input.requestId).not.toBe(initial.input.requestId);
  accepted.receive('**Safe** <em data-model-output="1">text</em>');
  second.resolve(undefined);
  await vi.waitFor(() => expect(document.querySelector('strong')?.textContent).toBe('Safe'));
  expect(document.querySelector('article.answer details summary')?.textContent).toContain('First text in');
  expect(document.querySelector('[data-model-output]')).toBeNull();

  type('Next message');
  button('Send').click();
  await vi.waitFor(() => expect(calls.sendChat.mock.calls).toHaveLength(3));
  expect(sending().input.messages).toEqual([
    { role: 'user', content: expect.stringMatching(/^Answer in Markdown.*OpenUI.*User request:\nFirst line\nSecond line$/s) },
    { role: 'assistant', content: '**Safe** <em data-model-output="1">text</em>' },
    { role: 'user', content: 'Next message' },
  ]);
  third.reject(new Error('private transport text'));
  await vi.waitFor(() => expect(alert()).toContain('could not finish'));
  expect(alert()).not.toContain('private transport text');
  expect(draft()).toBe('Next message');
});

it('shows an unavailable catalog with retry and isolates unsent drafts by origin and account', async () => {
  calls.listChatModels.mockRejectedValueOnce(new Error('not available')).mockResolvedValue({ data: [] });
  mountAt(LOCAL);
  await vi.waitFor(() => expect(alert()).toContain('Could not load local models'));
  button('Refresh models').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('No chat models are available'));
  expect(document.querySelector('.setup details')?.textContent).toContain('anima model address register --device <device-id>');
  expect(calls.listChatModels.mock.calls).toEqual([[LOCAL], [LOCAL]]);
  type('Unsent note');
  if (app !== undefined) await unmount(app);
  app = undefined;
  mountAt('https://other.example.test');
  expect(draft()).toBe('');
  if (app !== undefined) await unmount(app);
  app = undefined;
  mountAt(LOCAL, 'operator-two');
  expect(draft()).toBe('');
  if (app !== undefined) await unmount(app);
  app = undefined;
  mountAt(LOCAL);
  await vi.waitFor(() => expect(draft()).toBe('Unsent note'));
  expect(calls.sendChat.mock.calls).toHaveLength(0);
});

it('keeps an unreadable saved conversation intact and blocks partial replay', async () => {
  const key = chatKey(LOCAL, 'operator-one');
  const raw = JSON.stringify({ draft: 'Old draft', turns: [
    { id: 'first', model: 'local', prompt: 'Old prompt', answer: 'Old reply' },
    { id: 'second', model: 'local', prompt: 'Next prompt', answer: null },
  ] });
  localStorage.setItem(key, raw);
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'local' }] });
  mountAt(LOCAL);
  await vi.waitFor(() => expect(alert()).toContain('The saved chat could not be read'));
  expect(document.body.textContent).not.toContain('Old reply');
  type('A new draft');
  button('Send').click();
  expect(calls.sendChat).not.toHaveBeenCalled();
  expect(localStorage.getItem(key)).toBe(raw);
});

it('lists hub models without granting send access until native registration succeeds', async () => {
  calls.listChatModels.mockRejectedValueOnce('Register the model address for this hub first.')
    .mockResolvedValue({ data: [{ id: 'ready' }] });
  mountAt(LOCAL, 'operator-one', () => Promise.resolve([{ id: 'remote' }, { id: 'remote' }]));
  await vi.waitFor(() => expect(alert()).toContain('register Chat automatically'));
  expect(picker().getAttribute('aria-label')).toBe('Model, remote');
  type('Show me a summary');
  button('Send').click();
  expect(calls.sendChat).not.toHaveBeenCalled();
  button('Refresh models').click();
  await vi.waitFor(() => expect(picker().getAttribute('aria-label')).toBe('Model, ready'));
  expect(alert()).toBe('');
  expect(button('Send').getAttribute('aria-disabled')).toBe('false');
});

it('keeps the draft and explains that automatic registration cannot restore access', async () => {
  calls.listChatModels.mockRejectedValue('The hub did not allow first-time model registration.');
  mountAt(LOCAL);
  await vi.waitFor(() => expect(alert()).toContain('cannot restore revoked access'));
  type('Keep this draft');
  button('Refresh models').click();
  await vi.waitFor(() => expect(calls.listChatModels).toHaveBeenCalledTimes(2));
  expect(draft()).toBe('Keep this draft');
  expect(button('Send').getAttribute('aria-disabled')).toBe('true');
});

it('opens the exact picker selection instead of the first available model', async () => {
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'first' }, { id: 'second' }] });
  calls.sendChat.mockResolvedValue(undefined);
  app = mount(Conversation, { target: document.body, props: { origin: LOCAL, key: null, selection: { model: 'second' } } });
  await vi.waitFor(() => expect(picker().getAttribute('aria-label')).toBe('Model, second'));
  type('local only');
  button('Send').click();
  expect(sending().input.model).toBe('second');
});


it.each(['completion', 'cancellation'])('applies the latest picker handoff after reply %s', async (finish) => {
  const reply = Promise.withResolvers<unknown>();
  const stopped = Promise.withResolvers<undefined>();
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'first' }, { id: 'second' }, { id: 'third' }] });
  calls.sendChat.mockReturnValue(reply.promise);
  calls.cancelChat.mockReturnValue(stopped.promise);
  const chat = new PlainConversation(LOCAL, null);
  await chat.loadModels();
  chat.draft = 'Original question';
  const sent = chat.ask();
  sending().receive('Original reply');
  await chat.loadModels('second');
  const cancelling = finish === 'cancellation' ? chat.stop() : undefined;
  await chat.loadModels('third');
  expect(chat.model).toBe('first');
  expect(calls.listChatModels).toHaveBeenCalledTimes(1);
  reply.resolve(undefined);
  await sent;
  stopped.resolve(undefined);
  await cancelling;
  await vi.waitFor(() => expect(chat.model).toBe('third'));
  expect(chat.turns.map((turn) => turn.model)).toEqual(cancelling ? [] : ['first']);
  expect(chat.draft).toBe(cancelling ? 'Original question' : '');
  expect(calls.listChatModels).toHaveBeenCalledTimes(2);
  chat.close();
});

it('does not redirect existing history to a different runtime during a partial refresh', async () => {
  calls.listChatModels.mockResolvedValueOnce({ data: [{ id: 'hosted' }] }).mockResolvedValue({ data: [{ id: '@ollama/local' }] });
  const chat = new PlainConversation(LOCAL, null);
  await chat.loadModels();
  chat.draft = 'Keep this local';
  await chat.loadModels();
  expect(chat.model).toBe('');
  expect(chat.canSend).toBe(false);
  expect(chat.listProblem).toContain('no longer available');
  await chat.loadModels();
  expect(chat.canSend).toBe(false);
  chat.selectModel('@ollama/local');
  expect(chat.canSend).toBe(true);
  chat.close();
});

it('retains every exchange and the unsent draft at the local turn limit', async () => {
  const key = chatKey(LOCAL, 'operator-one');
  const turns = Array.from({ length: MAX_TURNS }, (_, index) => ({
    id: String(index), model: 'local', prompt: 'Question ' + index, answer: 'Reply ' + index,
  }));
  const saved = { turns, draft: 'Draft at capacity' };
  expect(writeChat(key, null, saved).issue).toBeUndefined();
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'local' }] });
  const chat = new PlainConversation(LOCAL, key);
  chat.restore();
  await chat.loadModels();
  expect(chat.historyFull).toBe(true);
  expect(chat.canSend).toBe(false);
  await chat.ask();
  expect(calls.sendChat).not.toHaveBeenCalled();
  expect(chat.turns).toEqual(turns);
  expect(chat.draft).toBe(saved.draft);
  expect(readChat(key).saved).toEqual(saved);
  chat.close();
});

it('refuses an oversized combined history without losing earlier turns or the latest prompt', async () => {
  const key = chatKey(LOCAL, 'operator-one');
  const turns = ['first', 'second'].map((id) => ({ id, model: 'local', prompt: id, answer: 'a'.repeat(MAX_ANSWER) }));
  const saved = { turns, draft: 'A third question' };
  expect(writeChat(key, null, saved).issue).toBeUndefined();
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'local' }] });
  calls.sendChat.mockImplementation(async (input, receive) => receive(JSON.stringify(input.messages).includes(saved.draft) ? 'b'.repeat(MAX_ANSWER) : 'Recap'));
  const chat = new PlainConversation(LOCAL, key);
  chat.restore();
  await chat.loadModels();
  const sending = chat.ask();
  await vi.waitFor(() => expect(chat.summary.review?.text).toBe('Recap'));
  chat.summary.decide(true);
  await sending;
  expect(chat.messageProblem).toContain('exceed the local history limit');
  expect(chat.draft).toBe(saved.draft);
  expect(chat.turns).toEqual(turns);
  expect(readChat(key).saved).toEqual(saved);
  chat.close();
});
