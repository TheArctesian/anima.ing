import { settingsFileCommand as command } from '$lib/desktop/settings/file';
import { capabilities } from '$lib/platform/platform';
import { applyPreferences, localPreferences, record, validatePreferences } from './preferences';
import { settingsFileState } from './state.svelte';

export interface SettingsDocument {
  version: 1;
  appearance?: Record<string, unknown>;
  code?: Record<string, unknown>;
  hubs?: Record<string, unknown>;
}
interface Shown { path: string; text: string | null }
let snapshot: { shown: Shown; document: SettingsDocument } | undefined;

let pending: Promise<unknown> = Promise.resolve();

function ordered<T>(operation: () => Promise<T>): Promise<T> {
  // Each caller receives its own failure; a failed operation must not block a later reload.
  const next = pending.then(operation, operation);
  pending = next;
  return next;
}

function parse(text: string | null): SettingsDocument {
  if (text === null) return { version: 1, ...localPreferences(), hubs: {} };
  const value: unknown = JSON.parse(text);
  if (!record(value) || value.version !== 1 || Object.keys(value).some((key) => !['version', 'appearance', 'code', 'hubs'].includes(key))) throw new Error('Invalid settings document.');
  for (const key of ['appearance', 'code', 'hubs']) if (value[key] !== undefined && !record(value[key])) throw new Error(`Invalid settings section: ${key}.`);
  const parsed = value as unknown as SettingsDocument;
  validatePreferences(parsed.appearance ?? {}, parsed.code ?? {});
  return parsed;
}

async function read(): Promise<{ shown: Shown; document: SettingsDocument }> {
  const shown = await command<Shown>('settings_file_read');
  settingsFileState.path = shown.path;
  snapshot = { shown, document: parse(shown.text) };
  return snapshot;
}

export function readSettingsFile(): Promise<SettingsDocument> { return ordered(async () => (await read()).document); }

export function patchSettingsFile(section: 'appearance' | 'code' | 'hubs', value: Record<string, unknown>): Promise<void> {
  return ordered(async () => {
    const current = snapshot ?? await read();
    const next = { ...current.document, [section]: { ...current.document[section], ...value } };
    validatePreferences(next.appearance ?? {}, next.code ?? {});
    const shown = await command<Shown>('settings_file_write', { expected: current.shown.text, document: next });
    snapshot = { shown, document: next };
    settingsFileState.problem = '';
  });
}

export async function saveLocalPreference(section: 'appearance' | 'code', value: Record<string, unknown>): Promise<void> {
  if (!capabilities().commandLine) return;
  try { await patchSettingsFile(section, value); }
  catch (error) { settingsFileState.problem = error instanceof Error ? error.message : 'Settings could not be saved.'; throw error; }
}

export function reloadSettingsFile(): Promise<void> {
  return ordered(async () => {
    const current = await read();
    if (current.shown.text === null) current.shown = await command<Shown>('settings_file_write', { expected: null, document: current.document });
    applyPreferences(current.document.appearance ?? {}, current.document.code ?? {});
    settingsFileState.problem = '';
    settingsFileState.revision += 1;
  });
}

export async function initializeSettingsFile(): Promise<void> {
  if (!capabilities().commandLine) return;
  try { await reloadSettingsFile(); }
  catch (error) { settingsFileState.problem = error instanceof Error ? error.message : 'Settings could not be loaded.'; }
}

export async function openSettingsFile(): Promise<void> { await command('settings_file_open'); }
