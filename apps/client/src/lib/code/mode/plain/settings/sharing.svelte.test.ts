// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import Conversation from '../Conversation.svelte';
import { PlainConversation } from '../chat.svelte';
import { writeChat } from '../record';

const calls = vi.hoisted(() => ({
  cancelChat: vi.fn(async () => undefined),
  listChatModels: vi.fn(async () => ({ data: [{ id: 'first' }, { id: 'second' }] })),
  sendChat: vi.fn(async (_request: unknown, receive: (text: string) => void) => receive('Reply')),
}));
vi.mock('$lib/desktop/model-chat', () => calls);
const origin = 'https://local.example.test';

afterEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
});

function click(name: string): void {
  const button = [...document.querySelectorAll('button')].find((node) => (node.getAttribute('aria-label') ?? node.textContent.trim()) === name);
  if (!button) expect.fail('Missing ' + name);
  button.click();
  flushSync();
}

it('asks before sharing restored messages through Open in Chat and sends only on explicit consent', async () => {
  window.matchMedia = (media: string) => ({ media, matches: false, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
  const key = 'saved';
  writeChat(key, null, {
    draft: 'Follow up', settings: { system: 'Be brief', temperature: null },
    turns: [{ id: '1', model: 'first', prompt: 'Question', answer: 'Answer' }],
  });
  const app = mount(Conversation, { target: document.body, props: { origin, key, selection: { model: 'second' } } });
  try {
    await vi.waitFor(() => expect(document.querySelector('[aria-label="Model, second"]')).toBeTruthy());
    click('Send');
    expect(document.body.textContent).toContain('previous messages and the system prompt');
    expect(document.querySelector('bdi')?.textContent).toBe('second');
    click('Cancel');
    expect(calls.sendChat).not.toHaveBeenCalled();
    click('Send');
    expect(calls.sendChat).not.toHaveBeenCalled();
    click('Share and send');
    expect(calls.sendChat.mock.calls[0]?.[0]).toMatchObject({
      model: 'second', messages: [{ content: 'Be brief' }, { content: expect.stringContaining('Question') }, { content: 'Answer' }, { content: 'Follow up' }],
    });
  } finally {
    await unmount(app);
  }
});

it('invalidates consent on refresh and never substitutes a different model after discovery failure', async () => {
  const chat = new PlainConversation(origin, null, async () => [{ id: 'second' }]);
  await chat.loadModels();
  chat.system = 'Private';
  chat.draft = 'Draft';
  chat.selectModel('second');
  await chat.ask();
  expect(chat.sharing).toBe('second');
  calls.listChatModels.mockRejectedValueOnce(new Error('Offline'));
  await chat.loadModels();
  await chat.loadModels();
  expect(chat.model).toBe('second');
  await chat.confirmShare();
  expect(calls.sendChat).not.toHaveBeenCalled();
  await chat.ask();
  await chat.confirmShare();
  expect(calls.sendChat).toHaveBeenCalledTimes(1);
  chat.draft = 'Again';
  await chat.ask();
  expect(calls.sendChat).toHaveBeenCalledTimes(2);
  chat.selectModel('first');
  chat.draft = 'Switch back';
  await chat.ask();
  expect(chat.sharing).toBe('first');
  expect(calls.sendChat).toHaveBeenCalledTimes(2);
  chat.close();
});
