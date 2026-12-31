// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import BrandMark from './BrandMark.svelte';
import { brandMark, type BrandMark as Mark } from './mark';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

it('HSE-020: an image match renders its coloured mark without repeating the program name to readers', () => {
  const mark = brandMark(['media'], ['lscr.io/linuxserver/jellyfin:latest']);
  app = mount(BrandMark, { target: document.body, props: { mark } });
  const tile = document.querySelector('span.tile.md');
  expect(tile?.getAttribute('aria-hidden')).toBe('true');
  const icon = tile?.querySelector('svg.icon-md');
  expect(icon?.getAttribute('focusable')).toBe('false');
  expect(icon?.querySelector('path')?.closest('[fill]')?.getAttribute('fill')).toBe('#00A4DC');
  expect(tile?.textContent).toBe('');
});

it('UI-014: a compact tile replaces its initial with an inherited-colour mark and clears it on reuse', () => {
  let mark = $state<Mark>(brandMark(['  archive'], []));
  app = mount(BrandMark, { target: document.body, props: { get mark() { return mark; }, size: 'sm' } });
  const tile = document.querySelector('span.tile.sm');
  expect(tile?.textContent).toBe('A');
  expect(tile?.getAttribute('aria-hidden')).toBe('true');
  expect(tile?.querySelector('svg')).toBeNull();

  mark = { icon: 'simple-icons:openai' };
  flushSync();
  expect(tile?.classList.contains('brand')).toBe(true);
  expect(tile?.querySelector('svg.icon-sm path')).not.toBeNull();
  expect(tile?.querySelector('path')?.closest('[fill]')).toBeNull();
  expect(tile?.textContent).toBe('');

  mark = { letter: '?' };
  flushSync();
  expect(tile?.textContent).toBe('?');
  expect(tile?.classList.contains('brand')).toBe(false);
  expect(tile?.querySelector('svg')).toBeNull();
  expect(tile?.getAttribute('aria-hidden')).toBe('true');
});

it('HSE-020: an unknown image uses its initial without creating a second control', () => {
  const mark = brandMark([], ['registry.example/team/snapshots:stable']);
  const target = document.body.appendChild(document.createElement('button'));
  target.textContent = 'Nightly snapshots';
  app = mount(BrandMark, { target, props: { mark } });
  const tile = target.querySelector('span.tile.md');
  expect(tile?.textContent).toBe('S');
  expect(tile?.getAttribute('aria-hidden')).toBe('true');
  expect(target.querySelector('svg, a, button, [tabindex]')).toBeNull();
});
