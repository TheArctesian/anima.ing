import { expect, it } from 'vitest';
import { agoText, healthWords, lastSyncText } from './health';

it('SRC-009: Paused says who paused it', () => {
  expect(healthWords({ health: 'PAUSED', pausedBy: 'OPERATOR' }).meaning).toContain('You paused it');
  expect(healthWords({ health: 'PAUSED', pausedBy: 'EXTENSION_OFF' }).meaning).toContain('extension');
});

it('SRC-003: the last sync reads as "Synced 4 min ago", or "Never synced"', () => {
  const now = new Date('2026-11-13T12:00:00Z');
  expect(lastSyncText('2026-11-13T11:56:00Z', now)).toBe('Synced 4 min ago');
  expect(lastSyncText(null, now)).toBe('Never synced');
  expect(agoText('2026-11-10T12:00:00Z', now)).toBe('3 days ago');
});
