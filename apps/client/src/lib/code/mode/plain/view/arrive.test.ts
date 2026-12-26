// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Places } from '$lib/motion/roles/flip';
import Conversation from '../Conversation.svelte';
import { chatKey, writeChat } from '../record';

const calls = vi.hoisted(() => ({
  listChatModels: vi.fn<() => Promise<unknown>>(),
  sendChat: vi.fn<() => Promise<unknown>>(),
  cancelChat: vi.fn<() => Promise<void>>(),
}));
const moved = vi.hoisted((): [string, number][] => []);
vi.mock('$lib/desktop/model-chat', () => calls);
vi.mock('$lib/motion/roles/flip', () => ({
  flip: (places: Places) => {
    for (const [element, from] of places) moved.push([element.classList.item(0) ?? '', from.top]);
    return { stop: () => undefined, finished: Promise.resolve() };
  },
}));

const ORIGIN = 'https://local.example.test';
const KEY = chatKey(ORIGIN, 'operator');
let app: ReturnType<typeof mount> | undefined;

/** The card stands at 300 in a new chat and at 500 under a thread; a notice puts the form 20 above the card there. */
function top(element: Element): number {
  const empty = document.querySelector('.chat')?.classList.contains('empty') === true;
  if (element.matches('.card')) return empty ? 300 : 500;
  if (element.matches('form.composer')) return empty ? 300 : 480;
  return element.matches('.exchange') ? 100 : 0;
}

beforeEach(() => {
  window.matchMedia = (query: string) => ({ matches: false, media: query, addEventListener: () => undefined, removeEventListener: () => undefined }) as unknown as MediaQueryList;
  Element.prototype.animate ??= () => ({ cancel: () => undefined, finished: Promise.resolve() }) as unknown as Animation;
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function rect(this: Element) {
    return new DOMRect(0, top(this), 200, 40);
  });
  localStorage.clear();
  moved.length = 0;
  calls.listChatModels.mockResolvedValue({ data: [{ id: 'local' }] });
  calls.sendChat.mockReturnValue(new Promise(() => undefined));
  calls.cancelChat.mockResolvedValue(undefined);
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.restoreAllMocks();
});

async function open(): Promise<void> {
  app = mount(Conversation, { target: document.body, props: { origin: ORIGIN, key: KEY } });
  flushSync();
  await vi.waitFor(() => expect(document.querySelector('button[aria-label="Model, local"]')).not.toBeNull());
}

function press(name: string): void {
  document.querySelector<HTMLButtonElement>(`button[aria-label^="${name}"]`)?.click();
  flushSync();
}

function write(text: string): void {
  document.querySelector('[role="textbox"]')?.dispatchEvent(new InputEvent('beforeinput', { inputType: 'insertText', data: text, bubbles: true, cancelable: true }));
  flushSync();
}

it('moves the composer from its place on screen at the first send, and back at Stop', async () => {
  await open();
  expect(moved).toEqual([]);

  write('Hello');
  press('Send');
  expect(moved).toEqual([['composer', 280], ['exchange', 300]]);

  moved.length = 0;
  press('Stop');
  expect(moved).toEqual([['composer', 500]]);
});

it('opens a saved chat with no motion, and then moves only the new exchange', async () => {
  writeChat(KEY, null, { draft: 'Next', turns: [{ id: 'one', model: 'local', prompt: 'Hello', answer: 'Hi' }] });
  await open();
  expect(moved).toEqual([]);

  press('Send');
  expect(moved).toEqual([['exchange', 500]]);
});
