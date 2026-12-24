// @vitest-environment jsdom
import { createRawSnippet, flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { HOSTING_SECTIONS } from '$lib/hosting/sections/sections';
import Layout from './+layout.svelte';

const location = $state({ pathname: '/hosting' });
vi.mock('$app/state', () => ({ page: { get url() { return location; }, route: { id: '/hosting' } } }));
vi.mock('$lib/extensions/store.svelte', () => ({ useExtensions: () => ({ status: 'loading' }) }));
vi.mock('$lib/hub/context', () => ({ useHub: () => ({}) }));
vi.mock('$lib/hosting/api', () => ({ hostingApi: () => ({ machines: () => Promise.resolve({ ok: true, value: [] }) }) }));

it('NAV-010: a retained Hosting layout updates the document title on each section change', async () => {
  document.title = 'Devices – Anima.ing';
  const children = createRawSnippet(() => ({ render: () => '<div></div>' }));
  const app = mount(Layout, { target: document.body, props: { children } });
  try {
    for (const { path, title } of HOSTING_SECTIONS) {
      location.pathname = path;
      flushSync();
      expect(document.title).toBe(`Hosting · ${title} – Anima.ing`);
    }
  } finally {
    await unmount(app);
    document.title = '';
  }
});
