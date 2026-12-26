import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({ signedIn: true });

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark']] as const) {
  test.describe('CVM-030 at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: width === 320 ? 640 : 800 }, hasTouch: width < 768 });
    test('select and clear a provider file without connecting', async ({ page, watch }, info) => {
      const providers = [{ key: 'google', name: 'Google Cloud', fields: [
        { key: 'key', label: 'Service account key', secret: true, file: true, required: true, help: 'A JSON key.', link: null, choices: [] },
      ] }];
      let writes = 0;
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (query.includes('mutation ConnectCloudAccount')) {
          writes++;
          return route.abort();
        }
        if (query.includes('query CloudProviders')) return route.fulfill({ json: { data: { cloudProviders: providers } } });
        if (query.includes('query CloudServers')) return route.fulfill({ json: { data: { cloudServers: [] } } });
        if (query.includes('query CloudAccounts')) return route.fulfill({ json: { data: { cloudAccounts: [] } } });
        return route.fallback();
      });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      await page.getByRole('button', { name: 'Add device', exact: true }).click();
      await page.getByRole('button', { name: 'Server in your own cloud' }).click();
      await page.getByRole('button', { name: 'Connect account' }).click();
      const file = page.getByLabel('Service account key');
      const connect = page.getByRole('button', { name: 'Connect', exact: true });
      await expect(file).toBeVisible();
      await expect(connect).toBeDisabled();
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      if (width === 320) {
        const selected = page.getByText('Google Cloud', { exact: true }).filter({ visible: true });
        await expect(selected).toBeVisible();
        expect(await selected.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
      }
      await file.setInputFiles({ name: 'sample-provider-project-europe-region-0000.json', mimeType: 'application/json', buffer: Buffer.from('{"sample":"fixture-only"}') });
      await expect(connect).toBeEnabled();
      const filename = page.getByText('sample-provider-project-europe-region-0000.json', { exact: true });
      await expect(filename).toBeVisible();
      await file.focus();
      await expect(file).toBeFocused();
      await file.scrollIntoViewIfNeeded();
      await page.screenshot({ path: info.outputPath('selected.png'), scale: 'css', animations: 'disabled' });
      await expect(file).toBeInViewport({ ratio: 1 });
      await expect(page.getByRole('dialog')).not.toContainText('fixture-only');
      await file.setInputFiles([]);
      await expect(filename).toHaveCount(0);
      await expect(connect).toBeDisabled();
      await page.getByRole('button', { name: 'Back', exact: true }).click();
      await expect(page.getByRole('button', { name: 'Connect account' })).toBeVisible();
      expect(writes).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
