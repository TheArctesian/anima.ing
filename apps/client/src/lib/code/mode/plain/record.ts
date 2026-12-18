import { LIMITS } from '../../composer/attachments/attach';

export interface Turn {
  readonly id: string;
  readonly model: string;
  readonly prompt: string;
  readonly answer: string;
}

// Bound rendered exchanges independently of the serialized history size. Never evict older turns.
export const MAX_TURNS = 512;
export const MAX_ANSWER = 512_000;
export const MAX_MODEL = 1_024;
const MAX_HISTORY = 1_100_000;
export const MAX_SYSTEM = 8_192;
const MAX_RECORD = MAX_HISTORY + (LIMITS.promptChars + MAX_SYSTEM) * 6 + 128;
const PREFIX = 'anima.plain-chat.conversation.v1:';

interface SavedChat {
  readonly settings?: { system: string; temperature: number | null };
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

function validSettings(value: unknown): value is NonNullable<SavedChat['settings']> {
  if (!record(value) || Object.keys(value).length !== 2) return false;
  const { system, temperature } = value;
  return typeof system === 'string' && system.length <= MAX_SYSTEM
    && (temperature === null || (typeof temperature === 'number' && temperature >= 0 && temperature <= 2));
}

function decode(raw: string): SavedChat | null {
  if (raw.length > MAX_RECORD) return null;
  try {
    const value: unknown = JSON.parse(raw);
    if (!record(value) || Object.keys(value).some((field) => !['draft', 'turns', 'settings'].includes(field))) return null;
    const { draft, turns } = value;
    if (typeof draft !== 'string' || draft.length > LIMITS.promptChars || !Array.isArray(turns) || turns.length > MAX_TURNS) return null;
    if (!turns.every(turn) || new Set(turns.map(({ id }) => id)).size !== turns.length || !fitsHistory(turns)) return null;
    const settings = value['settings'];
    if (settings === undefined) return { draft, turns };
    return validSettings(settings) ? { draft, turns, settings } : null;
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
    const raw = !saved.settings && saved.draft === '' && saved.turns.length === 0 ? null : JSON.stringify(saved);
    if (raw === expected) return { raw };
    if (raw === null) localStorage.removeItem(key);
    else localStorage.setItem(key, raw);
    return { raw };
  } catch {
    return { raw: expected, issue: 'unavailable' };
  }
}
