import { expect, it } from 'vitest';
import type { Progress } from '../steps/steps';
import { openingWait, waitText } from './waits';

const at = (progress: Partial<Progress>, display = true) =>
  openingWait({ ticketed: false, waking: false, opened: false, connected: false, stopped: false, ...progress }, display);

it.each([
  [{}, true, 'hub'],
  [{ ticketed: true, waking: true }, true, 'waking'],
  [{ ticketed: true }, true, 'device'],
  [{ ticketed: true, opened: true }, true, 'picture'],
  [{ ticketed: true, opened: true }, false, 'device'],
  [{ ticketed: true, opened: true, connected: true }, true, undefined],
  [{ ticketed: true, stopped: true }, true, undefined],
] as const)('TRL-006: progress %o of a display (%s) waits for %s', (progress, display, wait) => {
  expect(at(progress, display)).toBe(wait);
});

it('TRL-006: each wait is fixed text with the device name as plain text', () => {
  expect(waitText('hub', 'web-01')).toBe('Still connecting to the hub');
  expect(waitText('waking', 'web-01')).toBe('Still waking web-01');
  expect(waitText('device', '<b>web-01</b>')).toBe('Still reaching <b>web-01</b>');
  expect(waitText('picture', 'web-01')).toBe('Still waiting for the first picture');
});
