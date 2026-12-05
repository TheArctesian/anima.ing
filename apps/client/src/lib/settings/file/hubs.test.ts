import { describe, expect, it } from 'vitest';
import { parseHubSettings } from './hubs';

const periods = [{ subject: 'EVENTS' as const, days: 30, minDays: 1, maxDays: 365, defaultDays: 30 }];
const notifications = { certificateDays: [21, 7], template: { title: '{device}', body: 'Needs attention' } };

describe('settings file shared hub validation', () => {
  it('accepts notification defaults with a partial retention edit', () => {
    expect(parseHubSettings({ notifications, retention: { EVENTS: 14 } }, periods, ['{device}']))
      .toEqual({ notifications, retention: { EVENTS: 14 } });
  });

  it.each([
    { retention: { EVENTS: 0 } },
    { retention: { EVENTS: 366 } },
    { retention: { EVENTS: 1.5 } },
    { retention: { EVENTS: '14' } },
    { retention: { UNKNOWN: 14 } },
    { retention: { METRICS: 14 } },
    { notifications: { ...notifications, certificateDays: [7, 21] } },
    { notifications: { ...notifications, template: { title: '{secret}', body: 'Message' } } },
    { notifications: { ...notifications, token: 'not-a-real-token' } },
  ])('refuses invalid file input before any hub write: %j', (input) => {
    expect(() => parseHubSettings(input, periods, ['{device}'])).toThrow();
  });
});
