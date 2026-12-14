import { getContext, setContext } from 'svelte';
import { LIMITS } from '../attachments/attach';

export interface SavedPrompt {
  readonly id: string;
  readonly text: string;
}

export type StashScope = () => Promise<string | null>;
const KEY = Symbol('Code prompt stash');
const MAX_SAVED = 20;
const MAX_RECORD = 1_100_000;

export function providePromptStash(resolve: StashScope): void {
  setContext(KEY, resolve);
}

export function promptStash(): StashScope | undefined {
  return getContext<StashScope | undefined>(KEY);
}

export function stashKey(origin: string, account: string): string {
  return 'anima.code.prompt-stash.v1:' + JSON.stringify([origin, account]);
}

function savedPrompt(value: unknown): value is SavedPrompt {
  if (typeof value !== 'object' || value === null || !('id' in value) || !('text' in value)) return false;
  return typeof value.id === 'string' && value.id.length === 36 && typeof value.text === 'string' &&
    value.text.trim() !== '' && value.text.length <= LIMITS.promptChars;
}

export function savedPrompts(key: string): readonly SavedPrompt[] {
  const raw = localStorage.getItem(key);
  if (raw === null) return [];
  if (raw.length > MAX_RECORD) throw new Error('Saved prompts exceed the storage limit.');
  const rows: unknown = JSON.parse(raw);
  if (!Array.isArray(rows) || rows.length > MAX_SAVED || !rows.every(savedPrompt) ||
      new Set(rows.map(({ id }) => id)).size !== rows.length) throw new Error('Saved prompts could not be read.');
  return rows;
}

export function savePrompt(key: string, text: string): void {
  if (text.trim() === '' || text.length > LIMITS.promptChars) throw new Error('Enter a prompt within the draft limit.');
  const saved = savedPrompts(key);
  if (saved.some((row) => row.text === text)) return;
  const next = JSON.stringify([{ id: crypto.randomUUID(), text }, ...saved]);
  if (saved.length >= MAX_SAVED || next.length > MAX_RECORD) throw new Error('Remove a saved prompt before adding another.');
  localStorage.setItem(key, next);
}

export function removePrompt(key: string, id: string): void {
  localStorage.setItem(key, JSON.stringify(savedPrompts(key).filter((entry) => entry.id !== id)));
}
