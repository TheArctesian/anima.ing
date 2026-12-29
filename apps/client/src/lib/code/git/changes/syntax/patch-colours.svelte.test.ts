// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import PatchView from '../PatchView.svelte';

type Tokens = { content: string; color?: string }[][];
const tokenize = vi.hoisted(() => vi.fn<(text: string, language: string) => Promise<Tokens | null>>());
vi.mock('$lib/code/syntax/highlight', () => ({ highlight: tokenize }));

let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  tokenize.mockReset();
});

it('keeps a single search mark across tokens, with the original spacing, signs and coordinates', async () => {
  const path = 'example.ts';
  const text = '\tconst n = "<b>";  ';
  const patch = '@@ -4 +4 @@\n-old\n+' + text;
  const keyword = 'var(--shiki-token-keyword)';
  tokenize.mockResolvedValueOnce([[{ content: 'old' }]]).mockResolvedValueOnce([[
    { content: '\tconst', color: keyword }, { content: ' n = ' }, { content: '"<b>";  ', color: 'var(--shiki-token-string)' },
  ]]);
  const match = { path, row: 2, start: 3, end: 12 };
  app = mount(PatchView, { target: document.body, props: { path, patch, match } });
  flushSync();
  const added = document.querySelector('tr.added');
  const cell = added?.querySelector('td.text');
  await vi.waitFor(() => expect(cell?.querySelector('span')?.style.color).toBe(keyword));
  expect(cell?.textContent).toBe(text);
  expect(cell?.querySelector('b')).toBeNull();
  expect(cell?.querySelectorAll('mark[data-patch-match]')).toHaveLength(1);
  expect(cell?.querySelector('mark')?.textContent).toBe('nst n = "');
  expect(cell?.lastElementChild?.textContent).toBe('<b>";  ');
  expect(added?.querySelector('.sign')?.textContent).toContain('+');
  expect(document.querySelector('.removed .sign')?.textContent).toContain('-');
  expect([...document.querySelectorAll('.number')].map(node => node.textContent)).toEqual(['4', '', '', '4']);
});

it('ignores late colours after switching to a different file with the same patch', async () => {
  const props = $state({ path: 'sample.ts', patch: '@@ -0,0 +1 @@\n+value' });
  const pending = Promise.withResolvers<Tokens>();
  tokenize.mockReturnValueOnce(pending.promise).mockResolvedValueOnce(null);
  app = mount(PatchView, { target: document.body, props });
  flushSync();
  props.path = 'sample.txt';
  flushSync();
  pending.resolve([[{ content: 'value', color: 'var(--shiki-token-keyword)' }]]);
  await pending.promise;
  await Promise.resolve();
  flushSync();
  expect(tokenize).toHaveBeenCalledTimes(2);
  expect(document.querySelector('td.text')?.textContent).toBe('value');
  expect(document.querySelector('td.text span')).toBeNull();
});
