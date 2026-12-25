// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { worldwideStreets } from '$lib/devices/atlas/streets/streets.svelte';
import { BROWSER } from '$lib/platform/answers.fixture';
import OutsideConnections from './OutsideConnections.svelte';

const ORIGIN = 'https://hub.example';
vi.mock('$lib/platform/platform', () => ({ capabilities: () => BROWSER }));
vi.mock('$lib/hub/context', () => ({ useHub: () => ({ address: { origin: ORIGIN } }) }));

it('SET-004: Outside connections says what OpenFreeMap receives, sets the choice of the device map and opens the other sections', async () => {
  const onselect = vi.fn();
  const app = mount(OutsideConnections, { target: document.body, props: { onselect } });
  flushSync();
  expect(document.body.textContent).toContain('OpenFreeMap receives the hub’s IP and the areas viewed');
  const control = document.querySelector<HTMLButtonElement>('[role="switch"]');
  expect(control?.getAttribute('aria-checked')).toBe('false');
  control?.click();
  flushSync();
  expect(worldwideStreets(ORIGIN).on).toBe(true);
  document.querySelector<HTMLAnchorElement>('a[href="#settings-integrations"]')?.click();
  expect(onselect).toHaveBeenCalledExactlyOnceWith('settings-integrations');
  await unmount(app);
});
