// @vitest-environment jsdom
import { expect, it, vi } from 'vitest';
import { automatic, setAutomatic } from './automatic';

it('retains an opt-out across app initialization until explicit enrollment', async () => {
  const hub = 'https://hub.test';
  expect(automatic(hub)).toBe(true);
  await setAutomatic(hub, false);
  vi.resetModules();
  const again = await import('./automatic');
  expect(again.automatic(hub)).toBe(false);
  expect(again.automatic('https://other.test')).toBe(true);
  await setAutomatic(hub, true);
  expect(again.automatic(hub)).toBe(true);
});
