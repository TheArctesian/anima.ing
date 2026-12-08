// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import HostingToolbar from './HostingToolbar.svelte';
import { KeptSort } from './sort.svelte';
import { readWords } from './toolbar';

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

function open(props: Record<string, unknown> = {}): void {
  app = mount(HostingToolbar, { target: document.body, props: { find: 'Find a volume', search: '', ...props } });
  flushSync();
}

const press = (key: string) => window.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
const search = () => document.querySelector<HTMLInputElement>('input[type="search"]');

it('HSE-021: the key / opens the search, but is text in a field that has the focus', () => {
  open();
  const other = document.body.appendChild(document.createElement('textarea'));
  other.focus();
  press('/');
  expect(document.activeElement).toBe(other);
  other.blur();
  press('/');
  expect(document.activeElement).toBe(search());
});

it('HSE-021: the key / leaves the search of the list alone while a dialog over the list is open', () => {
  open();
  const dialog = document.body.appendChild(document.createElement('div'));
  dialog.setAttribute('aria-modal', 'true');
  press('/');
  expect(document.activeElement).not.toBe(search());
});

it('HSE-021: the toolbar has the parts in one order, says the time of the last read, and Refresh reads again', () => {
  const onrefresh = vi.fn();
  open({
    pills: [{ value: 'all', label: 'All', count: 4 }],
    pill: 'all',
    machines: [{ id: 'm-nas', name: 'nas' }],
    sorts: [{ value: 'name', label: 'Name' }],
    sort: 'name',
    readAt: Date.now() - 5000,
    onrefresh,
  });
  const parts = [...document.querySelectorAll('[role="toolbar"] > *')].map((part) => part.textContent.replace(/\s+/g, ' ').trim()).filter((text) => text !== '');
  expect(parts).toEqual(['All4', 'Find a volume', 'Machine All machines nas', 'Sort Name', 'Read 5 s ago', 'Refresh']);
  [...document.querySelectorAll('button')].find((button) => button.textContent.includes('Refresh'))?.click();
  expect(onrefresh).toHaveBeenCalledOnce();
});

it('HSE-021: a list with no Refresh shows no time of a read', () => {
  open();
  expect(document.body.textContent).not.toContain('Read');
});

it('says the age of the last read in words, and Not read yet before the first', () => {
  expect(readWords(null, 0)).toBe('Not read yet');
  expect(readWords(Date.parse('2026-12-04T10:00:00Z'), Date.parse('2026-12-04T10:03:00Z'))).toBe('Read 3 min ago');
});

it('HSE-021: a sort is kept on this computer for each list, and a sort that the list no longer has falls back to the first', () => {
  const kept = new Map<string, string>();
  const storage = { getItem: (key: string) => kept.get(key) ?? null, setItem: (key: string, value: string) => void kept.set(key, value) };
  const choices = [{ value: 'name', label: 'Name' }, { value: 'size', label: 'Size' }] as const;
  const sort = new KeptSort('anima.hosting.storage.sort', choices, storage);
  sort.value = 'size';
  expect(new KeptSort('anima.hosting.storage.sort', choices, storage).value).toBe('size');
  kept.set('anima.hosting.storage.sort', 'memory');
  expect(new KeptSort('anima.hosting.storage.sort', choices, storage).value).toBe('name');
  const broken = { getItem: () => { throw new Error('blocked'); }, setItem: () => { throw new Error('blocked'); } };
  const blocked = new KeptSort('anima.hosting.storage.sort', choices, broken);
  blocked.value = 'size';
  expect(blocked.value).toBe('size');
});
