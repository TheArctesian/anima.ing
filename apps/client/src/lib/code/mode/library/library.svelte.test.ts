// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations, played } from '$lib/forms/animations.fixture';
import { chatKey, readChat, writeChat } from '../plain/record';
import Library from './Library.svelte';
import { describe, erase, forget, load, revise } from './catalog';

const calls = vi.hoisted(() => ({
  listChatModels: vi.fn(async () => ({ data: [{ id: 'local' }] })),
  cancelChat: vi.fn(async () => undefined),
  sendChat: vi.fn(),
}));
vi.mock('$lib/desktop/model-chat', () => calls);

const origin = 'https://local.example.test';
const base = chatKey(origin, 'me');
const turn = { id: 'one', prompt: 'First line\nmore', answer: 'An unusual answer', model: 'local' };
let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
  Object.defineProperty(Element.prototype, 'getAnimations', { configurable: true, value: () => [] });
  played.length = 0;
  window.matchMedia = (media: string) => Object.assign(new EventTarget(), { media, matches: false }) as unknown as MediaQueryList;
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  localStorage.clear();
  document.body.replaceChildren();
});

function button(label: string): HTMLButtonElement {
  return [...document.querySelectorAll('button')].find((node) => (node.getAttribute('aria-label') ?? node.textContent.trim()).startsWith(label))
    ?? expect.fail('Missing ' + label);
}

function start(): void {
  app = mount(Library, { target: document.body, props: { base, origin, discover: async () => [] } });
  flushSync();
}

it('finds existing replies locally and preserves separate drafts when switching', () => {
  writeChat(base, null, { draft: 'Remember', turns: [turn] });
  writeChat(chatKey(origin, 'other'), null, { draft: 'Secret', turns: [] });
  start();
  expect(document.body.textContent).not.toContain('Secret');
  button('New chat').click();
  flushSync();
  const editor = document.querySelector('[role="textbox"]') ?? expect.fail('Missing editor');
  expect(editor.textContent).toBe('');
  editor.dispatchEvent(new InputEvent('beforeinput', { inputType: 'insertText', data: 'Second', bubbles: true, cancelable: true }));
  flushSync();
  const field = document.querySelector<HTMLInputElement>('input[type="search"]') ?? expect.fail('Missing search');
  field.value = 'UNUSUAL';
  field.dispatchEvent(new Event('input'));
  flushSync();
  expect(document.querySelectorAll('nav [aria-label^="Open chat"]')).toHaveLength(1);
  button('Open chat First line').click();
  flushSync();
  expect(document.querySelector('[role="textbox"]')?.textContent).toBe('Remember');
  expect(load(base).some((entry) => entry.title === 'Second')).toBe(true);
  expect(calls.sendChat).not.toHaveBeenCalled();
});

it('keeps pinned and archived details, guards stale edits and only removes the selected record', () => {
  const name = base + ':' + crypto.randomUUID();
  revise(describe(base, '', []), { updated: 10 });
  const first = describe(name, '', []);
  const pinned = revise(first, { title: 'Notes', pinned: true, archived: true, folder: 'Lab', updated: 1 });
  expect(load(base)[0]).toMatchObject({ title: 'Notes', details: { folder: 'Lab', archived: true } });
  expect(() => revise(first, { title: 'Stale' })).toThrow();
  expect(() => forget(pinned, () => false)).toThrow();
  expect(load(base)).toHaveLength(2);
  forget(pinned, () => true);
  expect(load(base).map((entry) => entry.key)).toEqual([base]);
});

it('refuses to switch away from a pending reply', async () => {
  writeChat(base, null, { draft: 'Question', turns: [] });
  calls.sendChat.mockReturnValueOnce(new Promise(() => undefined));
  start();
  await vi.waitFor(() => expect(button('Send').getAttribute('aria-disabled')).toBe('false'));
  button('Send').click();
  flushSync();
  button('New chat').click();
  flushSync();
  expect(button('Stop generation')).toBeDefined();
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('Finish the reply');
  expect(load(base)).toHaveLength(1);
});

it('reopens the chosen conversation without trusting a key from another account', async () => {
  revise(describe(base, '', []), { title: 'Pinned', pinned: true });
  start();
  button('New chat').click();
  flushSync();
  await unmount(app ?? expect.fail('Missing chat'));
  start();
  expect(document.querySelector('nav [aria-current]')?.textContent).toContain('New chat');
  await unmount(app ?? expect.fail('Missing chat'));
  const other = chatKey(origin, 'other');
  writeChat(other, null, { draft: 'Other account', turns: [] });
  localStorage.setItem(base + ':selected', other);
  start();
  expect(document.querySelector('nav [aria-current]')?.textContent).toContain('Pinned');
  expect(document.body.textContent).not.toContain('Other account');
});

it('deletes a chat that is not open only while its text is the text in the list', () => {
  writeChat(base, null, { draft: '', turns: [turn] });
  const listed = load(base)[0] ?? expect.fail('Missing chat');
  const other = [turn, { ...turn, id: 'two', prompt: 'Written in another window' }];
  localStorage.setItem(base, JSON.stringify({ draft: '', turns: other }));
  expect(erase(listed)).toBe(false);
  expect(readChat(base).saved?.turns).toHaveLength(2);
  expect(erase(load(base)[0] ?? expect.fail('Missing chat'))).toBe(true);
  expect(localStorage.getItem(base)).toBeNull();
});

it('preserves newer changes that do not affect the searchable text of a closed chat', () => {
  const first = writeChat(base, null, { draft: 'Deploy to staging', turns: [] });
  const listed = load(base)[0] ?? expect.fail('Missing chat');
  const revised = writeChat(base, first.raw, { draft: 'Deploy to STAGING', turns: [] });
  const updated = load(base)[0] ?? expect.fail('Missing chat');
  expect(listed.text).toBe(updated.text);
  expect(erase(listed)).toBe(false);
  const withSettings = writeChat(base, revised.raw, {
    draft: 'Deploy to STAGING', turns: [], settings: { system: 'Use local data', temperature: null },
  });
  expect(erase(updated)).toBe(false);
  expect(localStorage.getItem(base)).toBe(withSettings.raw);
});

it('moves the rows for a new chat, but not on first load, on a search or on opening another chat', () => {
  const rowsPlayed = () => played.splice(0).filter(({ element }) => element.matches('[data-thread]')).length;
  writeChat(base, null, { draft: '', turns: [turn] });
  revise(describe(base, '', [turn]), { updated: 10 });
  start();
  expect(rowsPlayed()).toBe(0);
  button('New chat').click();
  flushSync();
  expect(rowsPlayed()).toBeGreaterThan(0);
  button('Open chat First line').click();
  flushSync();
  expect(rowsPlayed()).toBe(0);
  const field = document.querySelector<HTMLInputElement>('input[type="search"]') ?? expect.fail('Missing search');
  for (const text of ['unusual', '']) {
    field.value = text;
    field.dispatchEvent(new Event('input'));
    flushSync();
    expect(rowsPlayed()).toBe(0);
  }
});
