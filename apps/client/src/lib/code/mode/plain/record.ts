import { LIMITS } from '../../composer/attachments/attach';

export interface Turn {
  readonly id: string;
  readonly model: string;
  readonly prompt: string;
  readonly answer: string;
}

export const MAX_TURNS = 24;
export const MAX_ANSWER = 512_000;
export const MAX_MODEL = 1_024;
const MAX_HISTORY = 1_100_000;
const MAX_RECORD = MAX_HISTORY + LIMITS.promptChars * 6 + 32;
const PREFIX = 'anima.plain-chat.conversation.v1:';

interface SavedChat {
  readonly draft: string;
  readonly turns: readonly Turn[];
}

export type StorageIssue = 'unavailable' | 'unreadable' | 'changed';
interface Read { readonly raw: string | null; readonly saved: SavedChat | null; readonly issue?: StorageIssue }
interface Write { readonly raw: string | null; readonly issue?: StorageIssue }

export function chatKey(origin: string, account: string): string {
  return PREFIX + JSON.stringify([origin, account]);
}

export function fitsHistory(turns: readonly Turn[]): boolean {
  return turns.length <= MAX_TURNS && JSON.stringify(turns).length <= MAX_HISTORY;
}

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function text(value: unknown, limit: number): value is string {
  return typeof value === 'string' && value.length <= limit && value.trim() !== '';
}

function turn(value: unknown): value is Turn {
  return record(value) && Object.keys(value).length === 4 && text(value['id'], 64) && text(value['model'], MAX_MODEL)
    && text(value['prompt'], LIMITS.promptChars) && text(value['answer'], MAX_ANSWER);
}

function decode(raw: string): SavedChat | null {
  if (raw.length > MAX_RECORD) return null;
  try {
    const value: unknown = JSON.parse(raw);
    if (!record(value) || Object.keys(value).length !== 2) return null;
    const { draft, turns } = value;
    if (typeof draft !== 'string' || draft.length > LIMITS.promptChars || !Array.isArray(turns) || turns.length > MAX_TURNS) return null;
    if (!turns.every(turn) || new Set(turns.map(({ id }) => id)).size !== turns.length || !fitsHistory(turns)) return null;
    return { draft, turns };
  } catch {
    return null;
  }
}

export function readChat(key: string): Read {
  try {
    const raw = localStorage.getItem(key);
    const saved = raw === null ? { draft: '', turns: [] } : decode(raw);
    return saved === null ? { raw, saved, issue: 'unreadable' } : { raw, saved };
  } catch {
    return { raw: null, saved: null, issue: 'unavailable' };
  }
}

export function writeChat(key: string, expected: string | null, saved: SavedChat): Write {
  try {
    if (localStorage.getItem(key) !== expected) return { raw: expected, issue: 'changed' };
    const raw = saved.draft === '' && saved.turns.length === 0 ? null : JSON.stringify(saved);
    if (raw === expected) return { raw };
    if (raw === null) localStorage.removeItem(key);
    else localStorage.setItem(key, raw);
    return { raw };
  } catch {
    return { raw: expected, issue: 'unavailable' };
  }
}
