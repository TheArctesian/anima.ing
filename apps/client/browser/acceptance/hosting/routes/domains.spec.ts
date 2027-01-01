import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ADDRESS, NOW, serveRoutes, type DnsState, type SyntheticDns } from './synthetic-dns';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const TOKEN = 'synthetic-token-value';
const needsCode = { message: 'Check the values.', extensions: { code: 'VALIDATION', fields: [{ field: 'totpCode', message: 'Give a new code of your authenticator app.' }] } };
const closed = { message: 'Five wrong codes were given. Approve the change in a browser, or try again in an hour.', extensions: { code: 'CONFLICT' } };

const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const list = (page: Page, name: string) => page.getByRole('group', { name: 'Lists of Routes' }).getByRole('button', { name: new RegExp(`^${name}`, 'u') });
const row = (page: Page, name: string) => page.getByRole('row').filter({ has: page.getByText(name, { exact: true }) });

async function open(page: Page, state: DnsState, search = ''): Promise<SyntheticDns> {
  await page.clock.setFixedTime(new Date(NOW));
  const seen = await serveRoutes(page, state);
  await page.goto(`/hosting/routes${search}`);
  await expect(button(page, 'media.example.com')).toBeVisible();
  return seen;
}

const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

for (const width of [320, 1280]) {
  const phone = width < 768;
  test.describe(`H355 Routes by domain at ${String(width)} px`, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('connect the provider, see every domain, and add one exact record', async ({ page, watch }) => {
      const seen = await open(page, 'unconnected');
      await button(page, 'Connect').click();
      const dialog = page.getByRole('dialog');
      await expect(dialog.getByRole('link', { name: 'Open Cloudflare' })).toHaveAttribute('href', 'https://dash.cloudflare.com/profile/api-tokens');
      await dialog.getByLabel('Paste the token').fill(TOKEN);
      await button(page, 'Show my domains').click();
      await expect(dialog).toHaveCount(0);
      await expect(row(page, 'harbour.example')).toContainText('Waits for its name servers');
      expect(await fits(page)).toBe(true);
      expect(await page.evaluate((token) => document.documentElement.outerHTML.includes(token) || JSON.stringify({ ...localStorage, ...sessionStorage }).includes(token), TOKEN)).toBe(false);

      await button(page, 'example.com').click();
      await expect(row(page, 'git.example.com')).toContainText(ADDRESS);
      await expect(row(page, 'photos.example.com').getByRole('button')).toHaveCount(0);
      await button(page, 'Add a record').click();
      await dialog.getByLabel('Name', { exact: true }).fill('wiki.example.com');
      await dialog.getByLabel('Value', { exact: true }).fill(ADDRESS);
      await button(page, 'Review').last().click();
      await expect(dialog.getByRole('group', { name: 'The change' })).toContainText('A wiki.example.com');
      expect(seen.writes.map(([name]) => name)).toEqual(['ConnectDnsAccount', 'PrepareDnsChange']);
      const approve = button(page, 'Add this record');
      if (phone) expect(await approve.evaluate((node) => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      await approve.click();
      await expect(page.getByRole('status').filter({ hasText: 'Added the DNS record of' })).toBeVisible();
      expect(seen.writes.at(-1)).toEqual(['ApproveDnsChange', { input: { id: 'change-2', digest: 'a'.repeat(64), totpCode: null } }]);
      expect(await fits(page)).toBe(true);
      expect(watch.pageErrors).toEqual([]);
    });

    test('the menu of a row stays in the window and gives the focus back', async ({ page, watch }) => {
      await open(page, 'connected');
      const last = button(page, 'Actions for wiki.example.com');
      await last.scrollIntoViewIfNeeded();
      await last.press('Enter');
      const menu = page.getByRole('menu', { name: 'Actions for wiki.example.com' });
      await expect(menu.getByRole('menuitem').first()).toBeFocused();
      const clear = await menu.evaluate((node) => {
        const box = node.getBoundingClientRect();
        const bar = innerWidth < 768 ? document.getElementById('main-nav')?.getBoundingClientRect().top ?? innerHeight : innerHeight;
        return box.top >= 0 && box.left >= 0 && box.right <= innerWidth && box.bottom <= bar;
      });
      expect(clear).toBe(true);
      await page.keyboard.press('Escape');
      await expect(menu).toHaveCount(0);
      await expect(last).toBeFocused();
      await last.press('Enter');
      await menu.getByRole('menuitem', { name: 'DNS records' }).press('Enter');
      await expect(page.getByRole('table', { name: 'DNS records of example.com' })).toBeVisible();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('H355 a change that a program asked for opens from its link, and nothing is written before the approval', async ({ page }) => {
  const seen = await open(page, 'connected', '?change=change-1');
  const dialog = page.getByRole('dialog', { name: 'Add this DNS record?' });
  await expect(dialog).toContainText('A paperless.example.com');
  await expect(dialog).toContainText('A program');
  expect(seen.writes).toEqual([]);
  await button(page, 'Cancel').click();
  await expect(dialog).toHaveCount(0);
  expect(seen.writes).toEqual([]);
});

test('H355 the app gives a code once, and a closed approval leads to the browser', async ({ page }) => {
  const seen = await open(page, 'connected');
  seen.refusal = needsCode;
  await button(page, 'Review').click();
  const dialog = page.getByRole('dialog');
  const approve = button(page, 'Add this record');
  await approve.click();
  await dialog.getByLabel('Authenticator code').fill('123456');
  seen.refusal = closed;
  await approve.click();
  await expect(dialog).toContainText('Five wrong codes were given.');
  await expect(dialog.getByRole('link', { name: 'Approve in a browser' })).toHaveAttribute('href', /\/hosting\/routes\?change=change-1$/u);
  await expect(dialog.getByLabel('Authenticator code')).toHaveCount(0);
  expect(seen.writes.map(([, variables]) => (variables as { input: { totpCode: string | null } }).input.totpCode)).toEqual([null, '123456']);
});

test('H355 a token that stopped leaves the routes in place', async ({ page }) => {
  await open(page, 'stopped');
  await list(page, 'Domains').click();
  await expect(page.getByRole('status').filter({ hasText: 'Cloudflare refused the token. Your routes keep working.' })).toBeVisible();
  await list(page, 'Hosts').click();
  await expect(row(page, 'media.example.com')).toContainText('Online');
});
