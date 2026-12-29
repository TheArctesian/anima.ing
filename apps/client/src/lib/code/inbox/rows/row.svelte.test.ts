// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { ListedRow } from '$lib/agent-threads/listing/listing';
import type { InboxRow } from '../inbox';
import Row from './Row.svelte';
import RowTitle from './RowTitle.svelte';

const NOW = new Date('2026-11-21T15:00:00Z');
const LISTED: ListedRow = { id: 't1', program: 'claude_code', title: 'Group the account rows', folder: '/w/anima', branch: null, model: null, started: null, last: new Date(NOW.getTime() - 60_000), tail: 'turn_ended', pinned: false, archived: false };

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); unobserve = vi.fn(); });
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
  vi.unstubAllGlobals();
});

/** The text a screen reader takes for the row's button: its words, without what is `aria-hidden`. */
function spokenName(button: Element): string {
  const copy = button.cloneNode(true) as Element;
  for (const hidden of copy.querySelectorAll('[aria-hidden="true"]')) hidden.remove();
  return (copy.textContent ?? '').replace(/\s+/g, ' ').trim();
}

function show(item: InboxRow, kind: 'card' | 'slim', shelf: 'list' | 'snoozed' | 'settled' = 'list', showNode = true): HTMLButtonElement {
  const target = document.createElement('ul');
  document.body.append(target);
  const none = (): void => undefined;
  app = mount(Row, { target, props: { item, kind, shelf, now: NOW, open: false, selected: false, renaming: false, marksOff: null, onclick: none, onMenu: none, onAct: none, onRename: none, onDismiss: none, showNode } });
  flushSync();
  return target.querySelector<HTMLButtonElement>('button.main') ?? expect.fail('no row button');
}

it('09 finding 5 (High): a row keeps "Approval" in its name, apart from the slot that hides under focus', () => {
  const button = show({ row: LISTED, state: 'asks', status: 'approval', project: 'anima', recedes: false, since: null, wakes: null }, 'card');
  button.focus();
  expect(button.querySelector('.slot')?.getAttribute('aria-hidden')).toBe('true');
  expect(spokenName(button)).toContain('Approval.');
});

it('a quiet row keeps its age, and a snoozed one-liner its wake time, in its name', () => {
  const quiet = show({ row: LISTED, state: 'done', status: null, project: 'anima', recedes: true, since: new Date(NOW.getTime() - 3 * 86_400_000), wakes: null }, 'card');
  expect(spokenName(quiet)).toContain('3d.');
  document.body.innerHTML = '';
  const snoozed = show({ row: LISTED, state: 'done', status: null, project: 'anima', recedes: true, since: null, wakes: new Date(NOW.getTime() + 3_600_000) }, 'slim', 'snoozed');
  expect(spokenName(snoozed)).toContain('Wakes in 1h.');
});

it('a row names its program by its mark, with the name as its spoken name and tip', () => {
  const button = show({ row: { ...LISTED, program: 'codex' }, state: 'done', status: null, project: 'anima', recedes: true, since: null, wakes: null }, 'card');
  const mark = button.querySelector('.program [role="img"]');
  expect(mark?.getAttribute('aria-label')).toBe('Codex');
  expect(mark?.querySelector('svg')).not.toBeNull();
});

it('a branch shows by its name; "HEAD", a checkout on no branch, is not shown', () => {
  const card = (branch: string): HTMLButtonElement => show({ row: { ...LISTED, branch }, state: 'done', status: null, project: 'anima', recedes: true, since: null, wakes: null }, 'card');
  expect(card('code/sidebar-rows').querySelector('.branch')?.textContent).toBe('code/sidebar-rows');
  document.body.innerHTML = '';
  expect(card('HEAD').querySelector('.branch')).toBeNull();
});

it('TH183: line two names the node before the project and the branch; a list grouped by node leaves it to the section head', () => {
  const item: InboxRow = { row: { ...LISTED, branch: 'ui/sites' }, state: 'done', status: null, project: 'anima', recedes: true, since: null, wakes: null, node: { id: 'mac', name: 'MacBook Pro', here: false } };
  const mixed = show(item, 'card').querySelector('.where');
  expect(mixed?.querySelector('.node')?.textContent).toBe('MacBook Pro');
  expect(mixed?.textContent?.startsWith('MacBook Pro')).toBe(true);
  expect(mixed?.textContent).toContain('anima');
  document.body.innerHTML = '';
  const grouped = show(item, 'card', 'list', false).querySelector('.where');
  expect(grouped?.querySelector('.node')).toBeNull();
  expect(grouped?.textContent?.startsWith('anima')).toBe(true);
});

it('TH183: a row with no node, as before the page reads the other nodes, shows the project first', () => {
  const where = show({ row: LISTED, state: 'done', status: null, project: 'anima', recedes: true, since: null, wakes: null }, 'card').querySelector('.where');
  expect(where?.textContent?.startsWith('anima')).toBe(true);
});

it('DS-06: composing a thread title leaves Enter and Escape to the input method', () => {
  const onRename = vi.fn();
  app = mount(RowTitle, { target: document.body, props: { title: 'Draft', renaming: true, onRename } });
  flushSync();
  const field = document.querySelector('input') ?? expect.fail('missing title');
  field.value = '東京';
  for (const ime of [{ isComposing: true }, { keyCode: 229 }]) {
    for (const key of ['Enter', 'Escape']) {
      field.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, ...ime }));
      expect(onRename).not.toHaveBeenCalled();
    }
  }
  field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  field.blur();
  expect(onRename).toHaveBeenCalledExactlyOnceWith('東京');
});
