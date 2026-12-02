// @vitest-environment jsdom
import { beforeEach, expect, it, vi } from 'vitest';
import { storedTypefaces } from '$lib/typeface/typeface';
import { storedReader } from '$lib/code/settings/reader';

const command = vi.hoisted(() => vi.fn());
vi.mock('$lib/desktop/settings/file', () => ({ settingsFileCommand: command }));

beforeEach(() => { vi.resetModules(); command.mockReset(); localStorage.clear(); });

it('imports file preferences before rendering and reloads omitted fields to defaults', async () => {
  command.mockResolvedValue({ path: '/config/anima/settings.json', text: JSON.stringify({ version: 1, appearance: { theme: 'light', interfaceFont: 'opendyslexic' }, code: { fontSize: 19 } }) });
  const { reloadSettingsFile } = await import('./bridge');
  await reloadSettingsFile();
  expect(document.documentElement.dataset['theme']).toBe('light');
  expect(storedTypefaces(localStorage).ui).toBe('opendyslexic');
  expect(storedReader(localStorage).fontSize).toBe(19);
  command.mockResolvedValue({ path: '/config/anima/settings.json', text: '{"version":1}' });
  await reloadSettingsFile();
  expect(storedTypefaces(localStorage).ui).toBe('ibm-plex-sans');
  expect(storedReader(localStorage).fontSize).toBe(14);
});

it('refuses an invalid preference without partially applying it or writing the file', async () => {
  localStorage.setItem('anima.theme', 'dark');
  command.mockResolvedValue({ path: '/config/anima/settings.json', text: '{"version":1,"appearance":{"theme":"light"},"code":{"fontSize":999}}' });
  const { reloadSettingsFile } = await import('./bridge');
  await expect(reloadSettingsFile()).rejects.toThrow('Invalid settings value');
  expect(localStorage.getItem('anima.theme')).toBe('dark');
  expect(command).toHaveBeenCalledTimes(1);
});

it('migrates existing device choices only when settings.json does not exist', async () => {
  localStorage.setItem('anima.theme', 'light');
  command.mockResolvedValueOnce({ path: '/config/anima/settings.json', text: null });
  command.mockResolvedValueOnce({ path: '/config/anima/settings.json', text: '{"version":1,"appearance":{"theme":"light"}}' });
  const { reloadSettingsFile } = await import('./bridge');
  await reloadSettingsFile();
  expect(command).toHaveBeenLastCalledWith('settings_file_write', expect.objectContaining({ expected: null, document: expect.objectContaining({ appearance: expect.objectContaining({ theme: 'light' }) }) }));
});
