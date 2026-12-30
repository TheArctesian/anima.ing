// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import SourceView from './SourceView.svelte';

type Tokens = { content: string; color?: string }[][];
const tokenize = vi.hoisted(() => vi.fn<(text: string, language: string) => Promise<Tokens | null>>());
vi.mock('$lib/code/syntax/highlight', () => ({ highlight: tokenize }));

let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  document.getSelection()?.removeAllRanges();
  if (app) await unmount(app);
  app = undefined;
  tokenize.mockReset();
});

const rows = () => [...document.querySelectorAll('code .row')];

it('keeps file lines, selected line and literal markup intact when the grammar loads', async () => {
  const props = $state({ path: 'dir.with.dots/example.TS', text: '<b>\r\n\r\nlast\r\n', line: 1 });
  const pending = Promise.withResolvers<Tokens>();
  tokenize.mockReturnValueOnce(pending.promise);
  app = mount(SourceView, { target: document.body, props });
  flushSync();
  expect(tokenize).toHaveBeenCalledWith('<b>\n\nlast\n', 'ts');
  const first = rows()[0];
  expect(first?.textContent).toBe('<b>');
  props.line = 3;
  flushSync();
  pending.resolve([[{ content: '<b>', color: 'var(--shiki-token-string)' }], [], [{ content: 'last' }], []]);
  await pending.promise;
  expect(rows()[0]).toBe(first);
  expect(document.querySelector('code b')).toBeNull();
  expect(first?.querySelector('span')?.style.color).toBe('var(--shiki-token-string)');
  expect(rows().map(row => row.textContent)).toEqual(['<b>', '', 'last', '']);
  expect(document.querySelectorAll('code br')).toHaveLength(2);
  expect(document.querySelector('[data-file-link-reveal]')?.getAttribute('data-n')).toBe('3');
  expect(tokenize).toHaveBeenCalledTimes(1);
});

it('discards a late result even when another file has identical source', async () => {
  const props = $state({ text: 'name', path: 'one.py' });
  const pending = Promise.withResolvers<Tokens>();
  tokenize.mockReturnValueOnce(pending.promise).mockResolvedValueOnce(null);
  app = mount(SourceView, { target: document.body, props });
  flushSync();
  props.path = 'other.name/README';
  flushSync();
  pending.resolve([[{ content: 'name', color: 'red' }]]);
  await pending.promise;
  expect(tokenize).toHaveBeenLastCalledWith('name', '');
  expect(rows()[0]?.textContent).toBe('name');
  expect(document.querySelector('code span')).toBeNull();
});

it('preserves an active selection made before colours arrive', async () => {
  const pending = Promise.withResolvers<Tokens>();
  tokenize.mockReturnValueOnce(pending.promise);
  app = mount(SourceView, { target: document.body, props: { path: 'Dockerfile', text: 'FROM alpine' } });
  flushSync();
  const range = document.createRange();
  const text = rows()[0]?.firstChild;
  if (!text) throw new Error('Missing initial source');
  range.setStart(text, 5);
  range.setEnd(text, 11);
  document.getSelection()?.addRange(range);
  pending.resolve([[{ content: 'FROM alpine', color: 'red' }]]);
  await pending.promise;
  expect(tokenize).toHaveBeenCalledWith('FROM alpine', 'dockerfile');
  expect(document.getSelection()?.toString()).toBe('alpine');
});
