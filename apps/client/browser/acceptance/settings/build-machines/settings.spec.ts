import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import { HUB_ORIGIN as origin } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

// Serve only the real settings assets. Never import the server, read an inventory or start a runner.
const assets = new URL('../../../../../../deploy/gate-runner/settings/', import.meta.url);
const token = 'synthetic-session';
const name = 'Example Mac';
const policy = /"Content-Security-Policy": "([^"]+)"/u.exec(readFileSync(new URL('server.ts', assets), 'utf8'))?.[1];
if (!policy) throw new Error('Expected the settings page policy');
const headers = { 'Content-Security-Policy': policy };
test.use({ launchOptions: { firefoxUserPrefs: { 'browser.chrome.site_icons': false } } });

function machines(enabled: boolean, included: boolean) {
  const reason = included ? (enabled ? 'Offline' : 'Account builds are off') : 'Excluded from builds';
  return { enabled, hosts: [{ id: 'example', name, included, reason }] };
}

async function open(page: Page, responses: (object | null)[]) {
  const posts: unknown[] = [];
  await page.route(origin + '/', route => route.fulfill({
    body: readFileSync(new URL('page.html', assets)), contentType: 'text/html; charset=utf-8', headers,
  }));
  await page.route(origin + '/settings.js', route => route.fulfill({
    body: readFileSync(new URL('settings.js', assets)), contentType: 'text/javascript', headers,
  }));
  await page.route(origin + '/account', async route => {
    const request = route.request();
    expect(request.method()).toBe('POST');
    expect(request.headers()['x-session']).toBe(token);
    posts.push(request.postDataJSON());
    const json: unknown = await responses.shift();
    if (json === undefined) throw new Error('Unexpected account request');
    return json === null ? route.fulfill({ status: 409, body: '' }) : route.fulfill({ json });
  });
  await page.goto(origin + '/#' + token);
  await expect(page.getByRole('heading', { name: 'Build machines (simulation)' })).toBeVisible();
  await expect(page).toHaveURL(origin + '/');
  return posts;
}

for (const width of [320, 1280]) {
  test.describe('Build machine settings at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 320, colorScheme: width === 320 ? 'dark' : 'light' });

    test('save switches one at a time and keep the exclusion on reload', async ({ page, watch }, info) => {
      let resume!: () => void;
      const saving = new Promise<void>(resolve => { resume = resolve; });
      const posts = await open(page, [
        machines(false, true), saving.then(() => machines(true, true)), machines(true, false), machines(true, false),
      ]);
      const account = page.getByRole('switch', { name: 'Use my Macs for builds' });
      const host = page.getByRole('switch', { name });
      await expect(page.getByText('Account builds are off')).toBeVisible();
      await expect(account).not.toBeChecked();
      await expect(host).toBeChecked();
      try {
        await account.press('Space');
        await expect(page.getByRole('status')).toHaveText('Saving…');
        await expect(account).toBeDisabled();
        await expect(host).toBeDisabled();
      } finally { resume(); }
      await expect(page.getByRole('status')).toHaveText('Saved');
      await expect(account).toBeFocused();
      await expect(account).toBeChecked();
      await expect(page.getByText('Offline')).toBeVisible();
      if (width === 320) await host.tap();
      else await host.press('Space');
      await expect(page.getByText('Excluded from builds')).toBeVisible();
      await expect(host).toBeFocused();
      await expect(host).not.toBeChecked();
      await page.reload();
      await expect(page.getByText('Excluded from builds')).toBeVisible();
      await expect(account).toBeChecked();
      await expect(host).not.toBeChecked();
      expect(posts).toEqual([{}, { id: 'account', enabled: true }, { id: 'example', enabled: false }, {}]);
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      expect(watch.pageErrors).toEqual([]);
      expect(watch.cspViolations).toEqual([]);
      await page.screenshot({ path: info.outputPath('excluded.png'), fullPage: true });
    });

    test('remove stale switches on save failure and retry without replaying the change', async ({ page, watch }, info) => {
      const posts = await open(page, [machines(true, true), null, { enabled: true, hosts: [] }]);
      await page.getByRole('switch', { name }).click();
      await expect(page.getByRole('alert')).toContainText('Could not verify the settings.');
      await expect(page.getByRole('switch')).toHaveCount(0);
      const retry = page.getByRole('button', { name: 'Retry' });
      await expect(retry).toBeVisible();
      await page.screenshot({ path: info.outputPath('retry.png'), fullPage: true });
      await retry.press('Enter');
      await expect(page.getByText('No compatible Macs found.')).toBeVisible();
      await expect(page.getByRole('alert')).toBeEmpty();
      await expect(retry).toBeHidden();
      await expect(page.getByRole('switch', { name: 'Use my Macs for builds' })).toBeChecked();
      expect(posts).toEqual([{}, { id: 'example', enabled: false }, {}]);
      expect(watch.pageErrors).toEqual([]);
      expect(watch.cspViolations).toEqual([]);
    });
  });
}
