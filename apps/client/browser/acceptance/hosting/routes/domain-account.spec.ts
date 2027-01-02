import { expect, test } from '../../../test-hub';
import { NOW, serveRoutes } from './synthetic-dns';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const width of [320, 1280]) {
  test.describe(`DNS account and panel navigation at ${String(width)} px`, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 320 });

    test('cancel disconnect, restore both openers and return from the record heading without writes', async ({ page, watch }) => {
      await page.clock.setFixedTime(new Date(NOW));
      const seen = await serveRoutes(page, 'connected');
      await page.goto('/hosting/routes');
      await expect(page.getByRole('button', { name: 'media.example.com', exact: true })).toBeVisible();
      const lists = page.getByRole('group', { name: 'Lists of Routes' });
      await lists.getByRole('button', { name: /^Domains/u }).click();

      const domains = page.getByRole('region', { name: 'Domains', exact: true });
      await expect(domains.getByRole('heading', { level: 2, name: 'Domains', exact: true })).toBeVisible();
      const account = domains.getByRole('button', { name: 'Cloudflare', exact: true });
      await account.press('Enter');
      const details = page.getByRole('dialog', { name: 'Cloudflare', exact: true });
      await expect(details.getByText('Home', { exact: true })).toBeVisible();
      await expect(details.getByText('Works', { exact: true })).toBeVisible();
      await expect(details.getByRole('button', { name: 'Replace the token' })).toBeVisible();
      const disconnect = details.getByRole('button', { name: 'Disconnect', exact: true });
      await disconnect.press('Enter');
      const confirm = page.getByRole('dialog', { name: 'Disconnect Cloudflare?', exact: true });
      await expect(confirm).toContainText('The hub deletes the token of Home');
      const cancel = confirm.getByRole('button', { name: 'Cancel', exact: true });
      await expect(cancel).toBeFocused();
      await cancel.press('Enter');
      await expect(confirm).toHaveCount(0);
      await expect(disconnect).toBeFocused();
      await page.keyboard.press('Escape');
      await expect(details).toHaveCount(0);
      await expect(account).toBeFocused();
      expect(seen.writes).toEqual([]);

      const zone = domains.getByRole('button', { name: 'example.com', exact: true });
      await zone.press('Enter');
      const records = page.getByRole('region', { name: /^Domains\s*example\.com$/u });
      await expect(records.getByRole('table', { name: 'DNS records of example.com' })).toBeVisible();
      const heading = records.getByRole('heading', { level: 2, name: /example\.com$/u });
      await heading.getByRole('button', { name: 'Domains', exact: true }).press('Enter');
      await expect(records).toHaveCount(0);
      await expect(zone).toBeVisible();
      await expect(account).toBeVisible();
      expect(seen.writes).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
