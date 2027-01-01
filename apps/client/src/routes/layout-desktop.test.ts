// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { settingsFileState } from '$lib/settings/file/state.svelte';
import { load } from './+layout';

const command = vi.hoisted(() => vi.fn());
vi.mock('$lib/desktop/settings/file', () => ({ settingsFileCommand: command }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => ({ commandLine: true }) }));

const loadFace = vi.fn<(face: string) => Promise<FontFace[]>>();

beforeEach(() => {
  const page = document.implementation.createHTMLDocument();
  Object.defineProperty(page, 'fonts', { value: { load: loadFace.mockResolvedValue([]) } });
  vi.stubGlobal('document', page);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetAllMocks();
  localStorage.clear();
  settingsFileState.problem = '';
});

it('MOT-007: desktop waits for the settings file before requesting the first interface font', async () => {
  localStorage.setItem('anima.typeface.ui', 'ibm-plex-sans');
  const read = Promise.withResolvers<{ path: string; text: string }>();
  command.mockReturnValueOnce(read.promise);

  const startup = load();
  await vi.waitFor(() => expect(command).toHaveBeenCalledWith('settings_file_read'));
  const requestsBeforeRead = loadFace.mock.calls.length;
  read.resolve({
    path: '/config/anima/settings.json',
    text: JSON.stringify({ version: 1, appearance: { interfaceFont: 'opendyslexic' } }),
  });
  await startup;

  expect(requestsBeforeRead).toBe(0);
  expect(document.documentElement.dataset['fontUi']).toBe('opendyslexic');
  expect(loadFace).toHaveBeenCalledWith(expect.stringContaining('OpenDyslexic Nerd Font Propo'));
  expect(loadFace).not.toHaveBeenCalledWith(expect.stringContaining('IBM Plex Sans'));
});

it('MOT-007: a failed desktop settings read reports the problem and starts with the cached font', async () => {
  localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  command.mockRejectedValueOnce(new Error('Cannot read settings'));

  await load();

  expect(settingsFileState.problem).toBe('Cannot read settings');
  expect(localStorage.getItem('anima.typeface.ui')).toBe('opendyslexic');
  expect(loadFace).toHaveBeenCalledWith(expect.stringContaining('OpenDyslexic Nerd Font Propo'));
});
