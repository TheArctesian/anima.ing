// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import Conversation from '../Conversation.svelte';
import { PlainConversation } from '../chat.svelte';
import { FORMAT } from '../openui';
import { chatKey, readChat } from '../record';

const calls = vi.hoisted(() => ({
  listChatModels: vi.fn(async () => ({ data: [{ id: 'local' }] })),
  sendChat: vi.fn(),
  cancelChat: vi.fn(),
}));
vi.mock('$lib/desktop/model-chat', () => calls);

const origin = 'https://local.example.test';
const key = chatKey(origin, 'operator');

afterEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
  vi.unstubAllGlobals();
});

it.each([false, true])('keeps settings with one chat and clears them with its history (narrow: %s)', async narrow => {
  vi.stubGlobal('matchMedia', (media: string) => ({
    media,
    matches: narrow && media.includes('width'),
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  }));
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
  const app = mount(Conversation, { target: document.body, props: { origin, key } });
  flushSync();
  document.querySelector<HTMLButtonElement>('[aria-label="Chat settings"]')?.click();
  flushSync();
  const system = document.querySelector('textarea') ?? expect.fail('No prompt');
  const temperature = document.querySelector<HTMLSelectElement>('[role="dialog"] select') ?? expect.fail('No temperature');
  system.value = 'Be brief';
  system.dispatchEvent(new Event('input', { bubbles: true }));
  temperature.selectedIndex = 1;
  temperature.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
  expect(app.canLeave()).toBe(true);
  await unmount(app);
  const restored = new PlainConversation(origin, key);
  restored.restore();
  await restored.loadModels();
  restored.draft = 'Hello';
  await restored.ask();
  expect(calls.sendChat).not.toHaveBeenCalled();
  expect(restored.sharing).toBe('local');
  await restored.confirmShare();
  expect(calls.sendChat.mock.calls[0]?.[0]).toMatchObject({
    temperature: 0,
    messages: [{ role: 'system', content: 'Be brief' }, { role: 'user', content: FORMAT + 'Hello' }],
  });
  const other = new PlainConversation(origin, key + ':other');
  other.restore();
  expect(other.customized).toBe(false);
  expect(restored.clear()).toBe(true);
  expect(restored.customized).toBe(false);
  expect(localStorage.getItem(key)).toBeNull();
  restored.draft = 'Again';
  await restored.ask();
  expect(calls.sendChat.mock.calls[1]?.[0]).not.toHaveProperty('temperature');
  expect(calls.sendChat.mock.calls[1]?.[0]).toMatchObject({ messages: [{ role: 'user', content: FORMAT + 'Again' }] });
  restored.close();
  other.close();
});

it('rejects invalid stored settings', () => {
  localStorage.setItem(key, JSON.stringify({ draft: '', turns: [], settings: { system: '', temperature: -1 } }));
  expect(readChat(key).issue).toBe('unreadable');
});
