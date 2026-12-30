import type { Page } from '@playwright/test';
import { standInShell } from '../../design/shell';
import { onOperations } from '../../gallery/steps';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });

async function replaceFile(page: Page, theme: string) {
  // Keep all file operations in the browser's desktop stand-in. Only the first read has an invalid version.
  await page.evaluate(value => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
    const original = shell.invoke;
    let valid = false;
    shell.invoke = (name, args) => {
      if (name !== 'settings_file_read') return original(name, args);
      const text = JSON.stringify({
        version: valid ? 1 : 2, appearance: { theme: value },
        hubs: { 'https://other.example.test': { retention: {} } },
      });
      valid = true;
      return Promise.resolve({ text, path: '~/.anima/settings.json' });
    };
  }, theme);
}

async function syntheticHub(page: Page) {
  let mutations = 0;
  await onOperations(page, ['SetNotificationSettings', 'SetRetention'], route => {
    mutations++;
    return route.abort();
  });
  await onOperations(page, ['Retention'], route => route.fulfill({ json: { data: { retention: [] } } }));
  await onOperations(page, ['NotificationSettings'], route => route.fulfill({ json: { data: {
    notificationSettings: { certificateDays: [7], template: { title: 'Alert', body: 'Details' }, placeholders: [] },
  } } }));
  return () => mutations;
}

for (const theme of ['light', 'dark']) {
  test('DS-03: reject a stale settings file and export the missing hub in ' + theme, async ({ page, watch }, info) => {
    await page.addInitScript(standInShell, { origin: HUB_ORIGIN, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
    const initial = theme === 'light' ? 'dark' : 'light';
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), initial);
    const mutations = await syntheticHub(page);
    await page.goto('/settings#settings-appearance');
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
    const reload = button('Reload settings');
    await expect(reload).toBeVisible();
    await expect(page.getByText('~/.anima/settings.json', { exact: true })).toBeVisible();
    await replaceFile(page, theme);
    await reload.press('Enter');
    const invalid = page.getByRole('alert').filter({ hasText: 'Invalid settings document.' });
    await expect(invalid).toBeVisible();
    await expect(page.locator('html')).toHaveAttribute('data-theme', initial);
    await capture('invalid');
    await reload.press('Enter');
    await expect(invalid).toHaveCount(0);
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    await button('Apply hub settings').press('Enter');
    const missing = page.getByRole('alert').filter({ hasText: 'No settings for this hub address.' });
    await expect(missing).toBeInViewport({ ratio: 1 });
    await expect(page.getByText(/Shorter retention periods can delete older records/)).toBeVisible();
    await capture('wrong-hub');
    const save = button('Export hub settings');
    await save.press('Enter');
    await expect(page.getByRole('status').filter({ hasText: 'Current hub settings exported.' })).toBeVisible();
    await expect(missing).toHaveCount(0);
    await expect(save).toBeFocused();
    await capture('exported');
    expect(mutations()).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
