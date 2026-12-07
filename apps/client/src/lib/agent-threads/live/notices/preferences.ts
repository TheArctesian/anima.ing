export const CODE_NOTICE_EVENTS = [
  { id: 'approval', label: 'Approvals' },
  { id: 'question', label: 'Questions' },
  { id: 'failed', label: 'Failed turns' },
  { id: 'finished', label: 'Finished turns' },
] as const;

export type CodeNoticeEvent = (typeof CODE_NOTICE_EVENTS)[number]['id'];

export interface NoticePreferences {
  readonly enabled: boolean;
  readonly events: readonly CodeNoticeEvent[];
  readonly quiet: boolean;
  readonly start: string;
  readonly end: string;
}

const DEFAULTS: NoticePreferences = {
  enabled: true, events: CODE_NOTICE_EVENTS.map(({ id }) => id), quiet: false, start: '22:00', end: '07:00',
};
const STORAGE_KEY = 'anima.code.notice-preferences';
const TIME = /^(?:[01]\d|2[0-3]):[0-5]\d$/;

export function storedNotices(storage?: Pick<Storage, 'getItem'>): NoticePreferences {
  try {
    const reader = storage ?? globalThis.localStorage;
    const value: unknown = JSON.parse(reader?.getItem(STORAGE_KEY) ?? 'null');
    return value !== null && typeof value === 'object' ? validated(value) : DEFAULTS;
  } catch {
    return DEFAULTS;
  }
}

function validated(value: object): NoticePreferences {
  const input: Partial<Record<keyof NoticePreferences, unknown>> = value;
  const chosen = input.events;
  return {
    enabled: input.enabled !== false,
    events: Array.isArray(chosen) ? CODE_NOTICE_EVENTS.map(({ id }) => id).filter((id) => chosen.includes(id)) : DEFAULTS.events,
    quiet: input.quiet === true,
    start: clock(input.start, DEFAULTS.start),
    end: clock(input.end, DEFAULTS.end),
  };
}

function clock(input: unknown, fallback: string): string {
  return typeof input === 'string' && TIME.test(input) ? input : fallback;
}

export function saveNotices(storage: Pick<Storage, 'setItem'>, settings: NoticePreferences): void {
  storage.setItem(STORAGE_KEY, JSON.stringify(settings));
}

function minutes(time: string): number {
  return Number(time.slice(0, 2)) * 60 + Number(time.slice(3));
}

export function allowsCodeNotice(settings: NoticePreferences, event: CodeNoticeEvent, now: Date): boolean {
  if (!settings.enabled || !settings.events.includes(event)) return false;
  if (!settings.quiet) return true;
  const current = now.getHours() * 60 + now.getMinutes();
  const start = minutes(settings.start);
  const end = minutes(settings.end);
  const quiet = start > end ? current >= start || current < end : current >= start && current < end;
  return !quiet;
}
