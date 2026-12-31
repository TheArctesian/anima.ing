// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { ENTRIES, QUEUED, fakeCalls } from '$lib/containers/containers.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { CatalogueCalls } from '../api';
import CataloguePicker from '../CataloguePicker.svelte';
import type { CatalogueMachine } from '../runs';
import { CatalogueStore } from '../store.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const VALUE = 'k7Qm2vX9pL4sT8wZ';
const COMPOSE = 'services:\n  app:\n    image: example/app@sha256:0\n    ports:\n      - target: 80\n        published: 8080\n';
const MACHINES: readonly CatalogueMachine[] = [{ id: 'm-nas', name: 'nas', state: 'UP', status: 'ready', problem: '', containers: [] }];

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function settle(): Promise<void> {
  for (let turn = 0; turn < 6; turn += 1) await Promise.resolve();
  flushSync();
}

function calls(): CatalogueCalls {
  const fake = fakeCalls();
  return {
    ...fake,
    entries: () => Promise.resolve({ ok: true, value: ENTRIES.map((entry) => entry.id === 'owntracks-recorder' ? { ...entry, composeFile: COMPOSE } : entry) }),
    install: () => Promise.resolve({ ok: true, value: { refusal: null, reason: null, apply: QUEUED,
      shownOnce: [{ variable: 'ADMIN_PASSWORD', label: 'Password of the user admin', value: VALUE }] } }),
    addresses: () => Promise.resolve({ ok: true, value: [
      { id: 'web-1', label: 'app', url: 'http://192.168.1.5:8080/' },
      { id: 'web-2', label: 'other', url: 'http://192.168.1.5:9000/' },
    ] }),
  };
}

const button = (label: string) => [...document.querySelectorAll('button')].find((each) => each.textContent.trim() === label);

it('H288: after the install the pane shows each named value once with its label, Copy and the address to sign in at', async () => {
  vi.useFakeTimers({ toFake: ['setTimeout'] });
  try {
    app = mount(CataloguePicker, { target: document.body, props: { store: new CatalogueStore(calls()), machines: MACHINES, machine: 'm-nas', open: true, onClose: () => undefined } });
    await settle();
    [...document.querySelectorAll<HTMLButtonElement>('.entries button')].find((each) => each.querySelector('.name')?.textContent.startsWith('OwnTracks'))?.click();
    flushSync();
    button('Install on nas')?.click();
    await settle();
    const shown = () => document.querySelector('section[aria-label="Values shown once"]');
    expect(shown()?.textContent).toContain('Shown once. Copy it now.');
    expect(shown()?.textContent).toContain('Password of the user admin');
    expect(shown()?.querySelector('code')?.textContent).toBe(VALUE);
    expect(button('Copy')).not.toBeUndefined();
    expect(shown()?.querySelector('a')).toBeNull();

    await vi.advanceTimersByTimeAsync(2000);
    await settle();
    const links = [...(shown()?.querySelectorAll('a') ?? [])];
    expect(links.map((link) => [link.textContent, link.getAttribute('href')])).toEqual([['Open', 'http://192.168.1.5:8080/']]);
    expect(document.body.innerHTML.split(VALUE)).toHaveLength(2);
    for (const live of document.querySelectorAll('[role="status"]')) expect(live.textContent).not.toContain(VALUE);

    button('Hide')?.click();
    flushSync();
    expect(shown()).toBeNull();
    expect(document.body.innerHTML).not.toContain(VALUE);
  } finally {
    vi.useRealTimers();
  }
});
