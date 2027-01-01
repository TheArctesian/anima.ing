import { readFileSync } from 'node:fs';
import { isRedirect } from '@sveltejs/kit';
import { parse } from 'svelte/compiler';
import { expect, it } from 'vitest';
import { load } from '../../routes/+page';

it('NAV-004: / redirects to /devices', () => {
  let thrown: unknown;
  try {
    load();
  } catch (error) {
    thrown = error;
  }
  expect(isRedirect(thrown)).toBe(true);
  expect(thrown).toMatchObject({ status: 307, location: '/devices' });
});

it('NAV-004: the root route contains only a comment or whitespace before the redirect', () => {
  const source = readFileSync(new URL('../../routes/+page.svelte', import.meta.url), 'utf8');
  const root = parse(source, { modern: true });
  expect(root.module ?? null).toBeNull();
  expect(root.instance ?? null).toBeNull();
  expect(root.css).toBeNull();
  expect(root.options).toBeNull();
  const content = root.fragment.nodes.filter(node => node.type !== 'Comment' && !(node.type === 'Text' && node.raw.trim() === ''));
  expect(content).toEqual([]);
});

it('Anima Code: an old link to /threads goes on to /code', async () => {
  const { load: threads } = await import('../../routes/threads/+page');
  let thrown: unknown;
  try {
    threads();
  } catch (error) {
    thrown = error;
  }
  expect(isRedirect(thrown)).toBe(true);
  expect(thrown).toMatchObject({ status: 308, location: '/code' });
});
