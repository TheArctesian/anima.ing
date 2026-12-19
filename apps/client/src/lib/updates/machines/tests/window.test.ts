import { expect, it } from 'vitest';
import { fieldsOf, inputOf, problemOf, sameFields, windowOpen } from '../automatic/window';

const WINDOW = { days: ['SAT' as const, 'SUN' as const], start: '22:00', hours: 6, timeZone: 'Europe/Paris' };

it('ROL-048: a window that passes midnight is open on the day after its day', () => {
  // Saturday 2026-12-19 at 23:30 in Paris (22:30 UTC), and Sunday 02:00 in Paris (01:00 UTC).
  expect(windowOpen(WINDOW, new Date('2026-12-19T22:30:00Z'))).toBe(true);
  expect(windowOpen(WINDOW, new Date('2026-12-20T01:00:00Z'))).toBe(true);
  expect(windowOpen(WINDOW, new Date('2026-12-20T05:00:00Z'))).toBe(false);
  expect(windowOpen(WINDOW, new Date('2026-12-18T22:30:00Z'))).toBe(false);
});

it('ROL-048: no window is open at any time', () => {
  expect(windowOpen(null, new Date())).toBe(true);
});

it('SET-005: the fields change only when a value changes, and any time is the null window', () => {
  const saved = fieldsOf(WINDOW);
  expect(sameFields(saved, fieldsOf(WINDOW))).toBe(true);
  expect(sameFields(saved, { ...saved, hours: 7 })).toBe(false);
  expect(sameFields(saved, { ...saved, days: ['SUN', 'SAT'] })).toBe(true);
  expect(inputOf(fieldsOf(null, 'Europe/Paris'))).toBeNull();
  expect(inputOf(saved)).toEqual({ days: ['SAT', 'SUN'], start: '22:00', hours: 6, timeZone: 'Europe/Paris' });
});

it('ROL-048: the browser\'s zone is the default of a new window, and each field has its sentence when the hub would refuse it', () => {
  expect(fieldsOf(null, 'America/Lima').timeZone).toBe('America/Lima');
  const fields = fieldsOf(WINDOW);
  expect(problemOf(fields)).toBeNull();
  expect(problemOf({ ...fields, days: [] })).toBe('Choose at least one day.');
  expect(problemOf({ ...fields, start: '25:00' })).toBe('Enter the start as HH:MM, such as 02:00.');
  expect(problemOf({ ...fields, hours: 25 })).toBe('Enter 1 to 24 hours.');
  expect(problemOf({ ...fields, timeZone: 'Mars/Base' })).toBe('Enter a time zone such as Europe/Paris.');
  expect(problemOf({ ...fields, anyTime: true, days: [] })).toBeNull();
});
