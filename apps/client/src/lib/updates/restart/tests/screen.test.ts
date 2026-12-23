// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { forgetScreen, rememberScreen, SCREEN_KEPT_MS, screenToReopen } from '../screen';

const NOW = 70_000_000;
const KEY = 'anima.update.screen';

afterEach(() => {
  localStorage.clear();
});

describe('the screen after the restart (UPD-003)', () => {
  it('UPD-003: the screen that was open is opened once by the start after the restart', () => {
    rememberScreen(localStorage, new URL('tauri://localhost/devices/abc?view=grid#cpu'), NOW);
    expect(screenToReopen(localStorage, NOW + 5_000)).toBe('/devices/abc?view=grid#cpu');
    expect(screenToReopen(localStorage, NOW + 6_000)).toBeNull();
  });

  it('UPD-003: a screen saved for a restart that did not occur is not opened at a later start', () => {
    rememberScreen(localStorage, new URL('tauri://localhost/logs'), NOW);
    expect(screenToReopen(localStorage, NOW + SCREEN_KEPT_MS + 1)).toBeNull();
    rememberScreen(localStorage, new URL('tauri://localhost/logs'), NOW);
    forgetScreen(localStorage);
    expect(screenToReopen(localStorage, NOW)).toBeNull();
  });

  it('UPD-003: a saved time in the future, from a clock that went back, is not opened', () => {
    rememberScreen(localStorage, new URL('tauri://localhost/logs'), NOW);
    expect(screenToReopen(localStorage, NOW - 1)).toBeNull();
  });

  it.each([
    '/welcome/hosted', '/sign-in', '/hub-sign-in', '/%77elcome/address',
    '/devices/..//another-host',
    '//evil.example/x',
    '/\\evil.example/x',
    'https://evil.example/',
    'javascript:alert(1)',
    'devices',
    '',
    `/${'a'.repeat(3000)}`,
  ])('UPD-003: a stored path %j that is not a path of this client is refused', (path) => {
    localStorage.setItem(KEY, JSON.stringify({ path, at: NOW }));
    expect(screenToReopen(localStorage, NOW)).toBeNull();
    expect(localStorage.getItem(KEY)).toBeNull();
  });

  it.each(['not json', '[]', 'null', '{"path":"/logs"}', '{"path":3,"at":1}', '{"path":"/logs","at":"now"}'])(
    'UPD-003: a stored value %j of the wrong form is refused and removed',
    (text) => {
      localStorage.setItem(KEY, text);
      expect(screenToReopen(localStorage, NOW)).toBeNull();
      expect(localStorage.getItem(KEY)).toBeNull();
    },
  );

  it('UPD-003: whatever text is stored, the answer is null or a path of this client (a property of 2000 random texts)', () => {
    let seed = 7;
    const next = (): number => {
      seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
      return seed;
    };
    const alphabet = ['/', '\\', ':', '.', '?', '#', '%', '@', 'a', 'Z', '0', ' ', '\t', '\n', 'é', '%2F', '//', 'http:'];
    for (let round = 0; round < 2000; round += 1) {
      const length = next() % 24;
      const path = Array.from({ length }, () => alphabet[next() % alphabet.length]).join('');
      localStorage.setItem(KEY, JSON.stringify({ path, at: NOW }));
      const opened = screenToReopen(localStorage, NOW);
      if (opened === null) continue;
      expect(opened.startsWith('/')).toBe(true);
      expect(opened.startsWith('//')).toBe(false);
      expect(new URL(opened, 'tauri://localhost').host).toBe('localhost');
    }
  });
});
