import { invoke } from '@tauri-apps/api/core';
const ERRORS: Record<string, string> = {
  Folder: 'The settings folder is unavailable.', Read: 'The settings file could not be read.',
  Invalid: 'The settings file is invalid. Correct it before saving settings.', Changed: 'The settings file changed. Reload it before saving again.',
  Write: 'The settings file could not be saved.', Open: 'The settings file could not be opened.',
};

export async function settingsFileCommand<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  try { return await invoke<T>(name, args); }
  catch (error) {
    // eslint-disable-next-line preserve-caught-error -- LOG-007: do not retain arbitrary IPC error content.
    throw new Error(typeof error === 'string' ? (ERRORS[error] ?? 'The settings file is unavailable.') : 'The settings file is unavailable.'); }
}
