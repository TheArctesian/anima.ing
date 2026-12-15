// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { overlayCovers } from '$lib/overlay/overlay.svelte';
import { cleanup, request, settle, show, useLayout } from './layout.fixture';
import Layout from '../../../routes/+layout.svelte';

vi.mock('motion', async (original) => (await import('./layout.fixture')).motionMock(original));
const webTabs: { readonly overlayOpen: boolean }[] = [];
vi.mock('$lib/web-interfaces/tab/WebTab.svelte', async (importOriginal) => {
  const actual = await importOriginal<typeof import('$lib/web-interfaces/tab/WebTab.svelte')>();
  return {
    default: (anchor: never, props: { readonly overlayOpen: boolean }) => {
      webTabs.push(props);
      return (
        actual.default as unknown as (anchor: never, props: unknown) => unknown
      )(anchor, props);
    },
  };
});

vi.mock('$app/state', async () => (await import('./layout.fixture')).appStateMock());
vi.mock('$lib/hub/hub', async (original) => (await import('./layout.fixture')).hubMock(original));
vi.mock('$lib/sessions/api', async (original) => (await import('./layout.fixture')).sessionsApiMock(original));
vi.mock('$lib/sessions/sessions.svelte', async (original) => (await import('./layout.fixture')).sessionsMock(original));

beforeEach(() => {
  webTabs.length = 0;
});
useLayout(Layout);

const web = {
  id: 'wi-1',
  deviceId: 'web-1',
  url: 'http://printer.lan/',
  label: 'Printer',
  pinnedFingerprintSha256: null,
};
const popOut = () => Promise.resolve();
const covered = () => webTabs.at(-1)?.overlayOpen;
const liveControl = () => {
  const control = document.querySelector<HTMLElement>('[aria-controls$="-panel"]');
  if (control === null) throw new Error('no live sessions control');
  return control;
};
const menuControl = () => {
  const control = document.querySelector<HTMLElement>('[aria-haspopup="menu"]');
  if (control === null) throw new Error('no tab menu control');
  return control;
};

function withWebTab() {
  const sessions = show(popOut);
  sessions.openSession(request);
  sessions.openWeb({
    deviceId: 'web-1',
    deviceName: 'nas',
    status: 'UP',
    web,
    origin: null,
  });
  flushSync();
  return sessions;
}

const escape = () => {
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
};

it.each([
  { name: 'the Live sessions popover', control: liveControl, close: () => { liveControl().click(); } },
  { name: 'a session tab menu', control: menuControl, close: escape },
])('MAT-008, WEB-005: opening $name sets overlayOpen and closing it clears it', async ({ control, close }) => {
  withWebTab();
  expect(covered()).toBe(false);
  control().click();
  await settle();
  expect(covered()).toBe(true);
  close();
  await settle();
  expect(covered()).toBe(false);
});

it('MAT-008, WEB-005: destroying the layout with a popover open lowers the count', async () => {
  withWebTab();
  liveControl().click();
  await settle();
  expect(overlayCovers()).toBe(true);
  await cleanup();
  expect(overlayCovers()).toBe(false);
});

it('MAT-008, WEB-005: opening, closing and opening again in one tick leaves the count at one', async () => {
  withWebTab();
  liveControl().click();
  liveControl().click();
  liveControl().click();
  await settle();
  expect(covered()).toBe(true);
  liveControl().click();
  await settle();
  expect(covered()).toBe(false);
});
