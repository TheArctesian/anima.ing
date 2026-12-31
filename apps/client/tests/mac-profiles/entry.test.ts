import * as svelte from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import Fixture from './Fixture.svelte';
import html from './index.html?raw';
import { trace } from './synthetic';

vi.stubGlobal('ResizeObserver', class { observe = vi.fn(); unobserve = vi.fn(); disconnect = vi.fn(); });
const network = vi.fn(() => { throw new Error('Unexpected network request'); });
vi.stubGlobal('fetch', network);
vi.stubGlobal('WebSocket', network);

afterEach(() => {
  expect(network).not.toHaveBeenCalled();
  expect(trace).toEqual([]);
});

function press(name: string) {
  const button = [...document.querySelectorAll('button')].find(item =>
    (item.getAttribute('aria-label') ?? item.textContent.trim()) === name);
  if (!button) throw new Error('Missing button ' + name);
  button.click();
  svelte.flushSync();
}

it('loads the offline variant through the local Profiles entry without network access', async () => {
  const page = new DOMParser().parseFromString(html, 'text/html');
  const policy = page.querySelector('meta[http-equiv="Content-Security-Policy"]')?.getAttribute('content');
  expect(policy?.split(';').map(rule => rule.trim()).sort()).toEqual([
    "base-uri 'none'", "connect-src 'none'", "default-src 'none'", "font-src data:",
    "form-action 'none'", "img-src data:", "script-src 'self'", "style-src 'self'",
  ]);
  expect([...page.querySelectorAll('[src], [href]')].map(item => item.getAttribute('src') ?? item.getAttribute('href')))
    .toEqual(['app.css', 'app.js']);
  expect(page.scripts).toHaveLength(1);
  expect(page.querySelector('head > link[rel="stylesheet"][href="app.css"]')).not.toBeNull();
  expect(page.querySelector('body > script[src="app.js"]')).not.toBeNull();

  // jsdom does not load the packaged IIFE. Run its actual entry with the same URL fragment.
  const url = location.href;
  history.replaceState(null, '', '#offline');
  const mounted = vi.spyOn(svelte, 'mount');
  try {
    await import('./entry');
    expect(mounted).toHaveBeenCalledTimes(1);
    svelte.flushSync();
    press('Profiles');
    const quick = document.querySelector<HTMLSelectElement>('select[aria-label="Quick Connect preference"]');
    expect(quick?.selectedOptions[0].label).toBe('Saved node offline');
    expect(document.body.textContent).toContain('Quick Connect picks another available node');
  } finally {
    for (const app of mounted.mock.results) if (app.type === 'return') await svelte.unmount(app.value);
    mounted.mockRestore();
    history.replaceState(null, '', url);
  }
});

const placeholder = 'Outside the Profiles fixture';

it('shows only the offline placeholder on map toggle and restores the filtered nodes', async () => {
  const app = svelte.mount(Fixture, { target: document.body, props: { variant: 'sample' } });
  try {
    svelte.flushSync();
    const search = document.querySelector<HTMLInputElement>('input[type=search]');
    if (!search) throw new Error('Missing node search');
    search.value = 'Paris';
    search.dispatchEvent(new Event('input', { bubbles: true }));
    svelte.flushSync();
    expect(document.body.textContent).not.toContain(placeholder);
    press('Show map');
    expect(search.closest('[hidden]')).not.toBeNull();
    expect(document.body.textContent).toContain(placeholder);
    expect(document.querySelector('canvas, iframe')).toBeNull();
    press('Hide map');
    expect(document.body.textContent).not.toContain(placeholder);
    expect(search.isConnected).toBe(true);
    expect(search.closest('[hidden]')).toBeNull();
    expect(search.value).toBe('Paris');
    expect(document.body.textContent).toContain('No matching nodes.');
  } finally {
    await svelte.unmount(app);
  }
});

it('substitutes an inert Settings panel and returns to the saved Profiles selection', async () => {
  const app = svelte.mount(Fixture, { target: document.body, props: { variant: 'sample' } });
  try {
    svelte.flushSync();
    press('Profiles');
    const quick = () => document.querySelector<HTMLSelectElement>('select[aria-label="Quick Connect preference"]');
    const field = quick();
    if (!field) throw new Error('Missing Quick Connect preference');
    field.value = 'fastest';
    field.dispatchEvent(new Event('change', { bubbles: true }));
    svelte.flushSync();
    press('Settings');
    expect(quick()).toBeNull();
    const panel = document.querySelector('.exit-scroll');
    expect(panel?.textContent.trim()).toBe(placeholder);
    expect(panel?.querySelector('a, button, input, select, [tabindex]')).toBeNull();
    press('Settings');
    expect(document.body.textContent).not.toContain(placeholder);
    expect(quick()?.value).toBe('fastest');
  } finally {
    await svelte.unmount(app);
  }
});
