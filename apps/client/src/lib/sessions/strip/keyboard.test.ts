// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { runs } from '$lib/motion/engine.fixture';
import { fake, openStarted, settle, show, showStarted, tabs, useLayout } from './layout.fixture';
import Layout from '../../../routes/+layout.svelte';

vi.mock('motion', async (original) => (await import('./layout.fixture')).motionMock(original));
vi.mock('$app/state', async () => (await import('./layout.fixture')).appStateMock());
vi.mock('$lib/hub/hub', async (original) => (await import('./layout.fixture')).hubMock(original));
vi.mock('$lib/sessions/api', async (original) => (await import('./layout.fixture')).sessionsApiMock(original));
vi.mock('$lib/sessions/sessions.svelte', async (original) => (await import('./layout.fixture')).sessionsMock(original));

useLayout(Layout);

it('keyboard: the selected tab is the one Tab stop, the arrows move focus, Delete closes', async () => {
  await showStarted(2);
  expect(tabs().map((tab) => tab.tabIndex)).toEqual([-1, 0]);
  tabs()[1]?.focus();
  tabs()[1]?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
  expect(document.activeElement).toBe(tabs()[0]);
  tabs()[0]?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Delete', bubbles: true }));
  await settle();
  expect(fake.port.end).toHaveBeenCalledExactlyOnceWith('session-1');
  expect(tabs()).toHaveLength(1);
});

it('S5 / ARIA: the tablist owns only tabs; Close and More are hidden from it and are not Tab stops', async () => {
  const sessions = show(vi.fn(() => Promise.resolve()));
  await openStarted(sessions);
  const strip = document.querySelector('[role="tablist"]');
  const exposed = [...(strip?.querySelectorAll('button') ?? [])].filter((button) => button.closest('[aria-hidden="true"]') === null);
  expect(exposed.map((button) => button.getAttribute('role'))).toEqual(['tab']);
  const others = [...(strip?.querySelectorAll<HTMLElement>('button[aria-hidden="true"]') ?? [])];
  expect(others.map((button) => button.tabIndex)).toEqual([-1, -1]);
});

it('S4: closing a tab with none selected sends focus to the tab in its place; the last one to the nav', async () => {
  const sessions = await showStarted(2);
  sessions.deselect();
  flushSync();
  tabs()[0]?.focus();
  tabs()[0]?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Delete', bubbles: true }));
  await settle();
  expect(document.activeElement).toBe(tabs()[0]);
  tabs()[0]?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Delete', bubbles: true }));
  await settle();
  expect(document.activeElement).toBe(document.querySelector('nav a[aria-current="page"]'));
});

it('UI-015: focus never rests inside the aria-hidden Close or More, on a press or a toggle-close', async () => {
  const sessions = show(vi.fn(() => Promise.resolve()));
  await openStarted(sessions);
  await openStarted(sessions);
  const hidden = () => document.activeElement?.closest('[aria-hidden="true"]') ?? null;
  const more = document.querySelector<HTMLElement>('[role="tablist"] [aria-haspopup="menu"]');
  more?.click();
  await settle();
  more?.focus();
  more?.click();
  await settle();
  expect(document.querySelector('[role="menu"]')).toBeNull();
  expect(hidden()).toBeNull();
  expect(document.activeElement?.getAttribute('role')).toBe('tab');
  const close = document.querySelector<HTMLElement>('button[aria-label="Close web-1 SSH session"]');
  const down = new PointerEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 });
  runs.length = 0;
  close?.dispatchEvent(down);
  expect(down.defaultPrevented).toBe(true);
  // The press feedback still runs (MOT-001), and the drag ignores the press (data-no-drag).
  expect(runs.map((run) => run.keyframes.at(-1))).toEqual([0.97, 0.97]);
  expect(document.querySelector('[data-dragging]')).toBeNull();
  close?.focus();
  expect(hidden()).toBeNull();
  close?.click();
  await settle();
  expect(hidden()).toBeNull();
  expect(tabs()).toHaveLength(1);
});
