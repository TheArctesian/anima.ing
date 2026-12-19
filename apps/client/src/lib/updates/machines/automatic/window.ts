import type { UpdateWindow, UpdateWindowInput } from '../api';

export type Day = UpdateWindow['days'][number];

export const DAYS: readonly { readonly day: Day; readonly label: string }[] = [
  { day: 'MON', label: 'Mon' },
  { day: 'TUE', label: 'Tue' },
  { day: 'WED', label: 'Wed' },
  { day: 'THU', label: 'Thu' },
  { day: 'FRI', label: 'Fri' },
  { day: 'SAT', label: 'Sat' },
  { day: 'SUN', label: 'Sun' },
];

/** The fields of the window as the person edits them; `anyTime` is the hub's null window (ROL-048). */
export interface WindowFields {
  readonly anyTime: boolean;
  readonly days: readonly Day[];
  readonly start: string;
  readonly hours: number;
  readonly timeZone: string;
}

export const browserZone = (): string => Intl.DateTimeFormat().resolvedOptions().timeZone;

/** The fields for a saved window; with none, the form offers a weekday evening in the browser's zone. */
export function fieldsOf(window: UpdateWindow | null, zone: string = browserZone()): WindowFields {
  if (window === null) return { anyTime: true, days: ['MON', 'TUE', 'WED', 'THU', 'FRI'], start: '02:00', hours: 4, timeZone: zone };
  return { anyTime: false, days: [...window.days], start: window.start, hours: window.hours, timeZone: window.timeZone };
}

/** What the hub is sent: null for any time. */
export const inputOf = (fields: WindowFields): UpdateWindowInput | null =>
  fields.anyTime ? null : { days: DAYS.map(({ day }) => day).filter((day) => fields.days.includes(day)), start: fields.start, hours: fields.hours, timeZone: fields.timeZone };

export function sameFields(a: WindowFields, b: WindowFields): boolean {
  if (a.anyTime && b.anyTime) return true;
  return a.anyTime === b.anyTime && a.start === b.start && a.hours === b.hours && a.timeZone === b.timeZone && DAYS.every(({ day }) => a.days.includes(day) === b.days.includes(day));
}

const START = /^([01]\d|2[0-3]):[0-5]\d$/u;

export function isZone(name: string): boolean {
  try {
    void new Intl.DateTimeFormat('en', { timeZone: name });
    return true;
  } catch {
    return false;
  }
}

/** The sentence for the first field that the hub would refuse, or null (ROL-048). */
export function problemOf(fields: WindowFields): string | null {
  if (fields.anyTime) return null;
  if (fields.days.length === 0) return 'Choose at least one day.';
  if (!START.test(fields.start)) return 'Enter the start as HH:MM, such as 02:00.';
  if (!Number.isInteger(fields.hours) || fields.hours < 1 || fields.hours > 24) return 'Enter 1 to 24 hours.';
  if (!isZone(fields.timeZone)) return 'Enter a time zone such as Europe/Paris.';
  return null;
}

const WEEKDAYS: readonly Day[] = ['SUN', 'MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT'];

/** The weekday and the minute of the day at `now` in the zone. */
function localTime(now: Date, timeZone: string): { weekday: number; minute: number } {
  const parts = new Intl.DateTimeFormat('en-US', { timeZone, weekday: 'short', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).formatToParts(now);
  const of = (type: string) => parts.find((part) => part.type === type)?.value ?? '';
  const weekday = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'].indexOf(of('weekday'));
  return { weekday, minute: Number(of('hour')) * 60 + Number(of('minute')) };
}

/**
 * True when `now` is in a window that opened on one of the days, today or the day before (ROL-048); the same rule as the hub's.
 * A change of the clock inside the window moves the end by an hour here.
 */
export function windowOpen(window: UpdateWindow | null, now: Date): boolean {
  if (window === null) return true;
  const [hour = 0, minute = 0] = window.start.split(':').map(Number);
  const start = hour * 60 + minute;
  const length = window.hours * 60;
  const local = localTime(now, window.timeZone);
  const today = WEEKDAYS[local.weekday];
  const yesterday = WEEKDAYS[(local.weekday + 6) % 7];
  const opened = (day: Day | undefined, minuteSince: number) => day !== undefined && window.days.includes(day) && minuteSince >= start && minuteSince < start + length;
  return opened(today, local.minute) || opened(yesterday, local.minute + 1440);
}
