// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import PageIndex from './PageIndex.svelte';

vi.mock('$app/paths', () => ({ resolve: (path: string) => '/console' + path }));

const ENTRIES = [
  { id: 'one', title: 'One', icon: 'carbon:settings' },
  { id: 'two', title: 'Two', icon: 'carbon:settings' },
  { id: 'three', title: 'Three', icon: 'carbon:settings' },
] as const;

const tops: Record<string, number> = {};

afterEach(() => {
  document.body.innerHTML = '';
  Reflect.deleteProperty(document, 'scrollingElement');
  vi.unstubAllGlobals();
});

function page(): () => void {
  vi.stubGlobal('innerHeight', 900);
  for (const entry of ENTRIES) {
    const section = document.createElement('section');
    section.dataset['section'] = entry.id;
    section.getBoundingClientRect = () => ({ top: tops[entry.id] ?? 0 }) as DOMRect;
    document.body.append(section);
  }
  const target = document.createElement('div');
  document.body.prepend(target);
  const view = mount(PageIndex, { target, props: { entries: ENTRIES, label: 'Sections' } });
  flushSync();
  return () => {
    unmount(view);
  };
}

const current = (): string | undefined => document.querySelector('a[aria-current="true"]')?.textContent.trim();

it('SET-001, D17: the current section is the last whose head has passed the top tenth of the window, as the page scrolls', () => {
  Object.assign(tops, { one: 100, two: 700, three: 1400 });
  const close = page();
  expect(current()).toBe('One');
  Object.assign(tops, { one: -500, two: 60, three: 900 });
  document.dispatchEvent(new Event('scroll'));
  flushSync();
  expect(current()).toBe('Two');
  close();
});

it('SET-001, D17: at the foot of the page the last section is current, though its head never reaches the top', () => {
  Object.assign(tops, { one: -1200, two: -300, three: 500 });
  Object.defineProperty(document, 'scrollingElement', { configurable: true, value: { scrollTop: 1000, scrollHeight: 1900 } });
  const close = page();
  expect(current()).toBe('Three');
  close();
});

it('R-224: the name of a group is written once, above the first link of the group', () => {
  const entries = [
    { ...ENTRIES[0], group: 'Hub' },
    { ...ENTRIES[1], group: 'Hub' },
    { ...ENTRIES[2], group: 'Connections' },
  ];
  const target = document.createElement('div');
  document.body.append(target);
  const view = mount(PageIndex, { target, props: { entries, label: 'Sections' } });
  flushSync();
  expect([...target.querySelectorAll('nav > *')].map((each) => each.textContent.trim())).toEqual(['Hub', 'One', 'Two', 'Connections', 'Three']);
  unmount(view);
});

it('SET-001 HSE-010: nested scrolling follows local sections without marking a moved page or an absent section', async () => {
  vi.stubGlobal('innerHeight', 900);
  const content = document.createElement('div');
  const first = document.createElement('section');
  const second = document.createElement('section');
  const moved = document.createElement('section');
  first.dataset['section'] = 'one';
  second.dataset['section'] = 'two';
  moved.dataset['section'] = 'routes';
  let top = 91;
  const measure = vi.fn(() => new DOMRect(0, top, 640, 200));
  second.getBoundingClientRect = measure;
  content.append(first, second, moved);
  document.body.append(content);
  const entries = [...ENTRIES, { id: 'routes', title: 'Routes', icon: 'carbon:settings', href: '/hosting/routes' }] as const;
  const view = mount(PageIndex, { target: document.body, props: { entries, label: 'Sections' } });
  flushSync();
  const nav = document.querySelector('nav[aria-label="Sections"]');
  expect([...document.querySelectorAll('nav a')].map(link => link.getAttribute('href'))).toEqual([
    '#one', '#two', '#three', '/console/hosting/routes',
  ]);
  expect(current()).toBe('One');
  top = 90;
  content.dispatchEvent(new Event('scroll'));
  flushSync();
  expect(current()).toBe('Two');
  expect(nav?.querySelectorAll('[aria-current]')).toHaveLength(1);
  second.remove();
  content.dispatchEvent(new Event('scroll'));
  flushSync();
  expect(current()).toBe('One');

  await unmount(view);
  content.append(second);
  measure.mockClear();
  content.dispatchEvent(new Event('scroll'));
  expect(measure).not.toHaveBeenCalled();
});
