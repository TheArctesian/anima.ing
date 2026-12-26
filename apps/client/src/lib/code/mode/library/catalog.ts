import { readChat, writeChat, type Turn } from '../plain/record';

export interface Details {
  title: string;
  folder: string;
  pinned: boolean;
  archived: boolean;
  updated: number;
}

export interface Entry {
  key: string;
  details: Details;
  /** Exact stored conversation when listed. Search text omits settings and folds case. */
  record: string | null;
  raw: string | null;
  title: string;
  model: string;
  text: string;
}

const SUFFIX = ':details';
const EMPTY: Details = { title: '', folder: '', pinned: false, archived: false, updated: 0 };

function validLabel(value: unknown, limit: number): value is string {
  return typeof value === 'string' && value.length <= limit;
}

function validTime(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && Math.abs(value) <= 8.64e15;
}

function decode(raw: string | null): Details {
  if (raw === null) return EMPTY;
  const parsed: unknown = JSON.parse(raw);
  if (typeof parsed !== 'object' || parsed === null || !('title' in parsed) || !('folder' in parsed)
    || !('pinned' in parsed) || !('archived' in parsed) || !('updated' in parsed)) throw new Error('Invalid chat details');
  const { title, folder, pinned, archived, updated } = parsed;
  if (!validLabel(title, 120) || !validLabel(folder, 60)
    || typeof archived !== 'boolean' || typeof pinned !== 'boolean' || !validTime(updated)) throw new Error('Invalid chat details');
  return { title, folder, pinned, archived, updated };
}

function headline(prompt: string): string {
  const first = prompt.trim().split(/[\r\n]/u, 1)[0] ?? '';
  return Array.from(first).slice(0, 60).join('');
}

export function describe(key: string, draft: string, turns: readonly Turn[], record = localStorage.getItem(key)): Entry {
  const raw = localStorage.getItem(key + SUFFIX);
  const details = decode(raw);
  const title = details.title || headline(turns[0]?.prompt ?? draft) || 'New chat';
  const model = turns.at(-1)?.model ?? '';
  const text = [title, draft, ...turns.flatMap(({ prompt, answer }) => [prompt, answer])].join('\n').toLowerCase();
  return { key, details, record, raw, title, model, text };
}

export function order(entries: Entry[]): Entry[] {
  return entries.sort((a, b) => Number(b.details.pinned) - Number(a.details.pinned)
    || b.details.updated - a.details.updated || a.key.localeCompare(b.key));
}

export function load(base: string): Entry[] {
  const keys = new Set<string>();
  for (let index = 0; index < localStorage.length; index++) {
    const name = localStorage.key(index);
    if (!name?.startsWith(base)) continue;
    const key = name.endsWith(SUFFIX) ? name.slice(0, -SUFFIX.length) : name;
    if (key === base || /^:[a-f0-9-]{36}$/u.test(key.slice(base.length))) keys.add(key);
  }
  if (!keys.size) keys.add(base);
  return order([...keys].map((key) => {
    const { raw, saved } = readChat(key);
    return describe(key, saved?.draft ?? '', saved?.turns ?? [], raw);
  }));
}

export function revise(entry: Entry, changes: Partial<Details>): Entry {
  const name = entry.key + SUFFIX;
  if (entry.raw !== localStorage.getItem(name)) throw new Error('Chat details changed');
  const details = { ...entry.details, ...changes };
  const raw = JSON.stringify(details);
  localStorage.setItem(name, raw);
  return { ...entry, details, raw };
}

export function forget(entry: Entry, clear: () => boolean): void {
  const name = entry.key + SUFFIX;
  if (entry.raw !== localStorage.getItem(name) || !clear()) throw new Error('Chat changed');
  localStorage.removeItem(name);
}

/* Compare the original record at the point of removal, as for a write in the open chat. */
export function erase(entry: Entry): boolean {
  return writeChat(entry.key, entry.record, { draft: '', turns: [] }).issue === undefined;
}
