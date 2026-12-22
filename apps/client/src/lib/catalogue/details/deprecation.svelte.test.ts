// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { ENTRIES, fakeCalls } from '$lib/containers/containers.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import CatalogueView from '../CatalogueView.svelte';
import { CatalogueStore } from '../store.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

it('H317: a deprecated entry is still listed, says why, links to its replacement, and its Install is off', async () => {
  const calls = fakeCalls();
  const [owntracks, ...others] = ENTRIES;
  if (owntracks === undefined) throw new Error('the fixture lists OwnTracks Recorder');
  const deprecated = {
    ...owntracks,
    deprecated: { note: 'Its project stopped.', replacement: { id: 'dawarich', name: 'Dawarich' } },
    install: { refusal: 'DEPRECATED' as const, reason: 'This entry is deprecated. Anima no longer installs it.', needsOpenToNetwork: false },
  };
  const store = new CatalogueStore({ ...calls, entries: () => Promise.resolve({ ok: true, value: [deprecated, ...others] }) });
  app = mount(CatalogueView, { target: document.body, props: { store, machines: [] } });
  await store.open();
  flushSync();
  store.select('owntracks-recorder');
  flushSync();
  const about = document.querySelector('section[aria-label="About OwnTracks Recorder"]');
  expect(about?.textContent).toContain('Deprecated: Its project stopped.');
  const link = [...(about?.querySelectorAll('a') ?? [])].find((each) => each.textContent === 'Use Dawarich');
  expect(link?.getAttribute('href')).toMatch(/\/hosting\/catalogue\?entry=dawarich$/);
  const install = [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Install');
  expect(install?.getAttribute('aria-disabled')).toBe('true');
  expect(document.getElementById('install-reason')?.textContent).toContain('Anima no longer installs it.');
});
