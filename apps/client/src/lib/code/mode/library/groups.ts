import type { Entry } from './catalog';

export interface Group {
  readonly label: string;
  readonly entries: readonly Entry[];
}

const DAY_MS = 86_400_000;
const LABELS = ['Pinned', 'Today', 'Yesterday', 'Previous 7 days', 'Older'] as const;

/** A chat that no message was sent in has no time yet: it is new, so it stands with the chats of today. */
function labelOf({ details, model }: Entry, midnight: number): (typeof LABELS)[number] {
  if (details.pinned) return 'Pinned';
  if (details.updated >= midnight || (details.updated === 0 && model === '')) return 'Today';
  if (details.updated >= midnight - DAY_MS) return 'Yesterday';
  return details.updated >= midnight - 7 * DAY_MS ? 'Previous 7 days' : 'Older';
}

/** Splits an ordered list by the day of the last message; the pinned chats come first and an empty group is left out. */
export function grouped(entries: readonly Entry[], now: Date): Group[] {
  const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  return LABELS.map((label) => ({ label, entries: entries.filter((entry) => labelOf(entry, midnight) === label) }))
    .filter((group) => group.entries.length > 0);
}
