import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({ signedIn: true });

async function checkActions(region: Locator, name: string, phone: boolean) {
  const control = region.getByRole('button', { name, exact: true });
  // The dialog enters at 98% scale. Measure the rendered target once the surface settles.
  await region.evaluate(async dialog => {
    await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
    await Promise.all(dialog.getAnimations().map(animation => animation.finished));
  });
  const box = await control.boundingBox();
  if (!box) throw new Error('Missing cloud action: ' + name);
  if (!phone) {
    // Firefox returns fractional viewport coordinates even for a 32px box.
    await expect(control).toHaveCSS('height', '32px');
    expect(await control.evaluate(node => node instanceof HTMLElement ? node.offsetHeight : 0)).toBe(32);
    return;
  }
  expect.soft(Math.min(box.height, box.width), name).toBeGreaterThanOrEqual(44);
  await control.scrollIntoViewIfNeeded();
  await expect(control).toBeInViewport({ ratio: 1 });
  expect(await control.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return [rect.top + 2, rect.bottom - 2].every(y => node.contains(document.elementFromPoint(rect.left + rect.width / 2, y)));
  }), name).toBe(true);
}

async function installProvider(page: Page) {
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
  return () => writes;
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark']] as const) {
  test.describe('CVM-030 at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: width === 320 ? 640 : 800 }, hasTouch: width < 768 });
    test('select and clear a provider file without connecting', async ({ page, watch }, info) => {
      const writes = await installProvider(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      await page.getByRole('button', { name: 'Add device', exact: true }).click();
      await page.getByRole('button', { name: 'New server in your cloud' }).click();
      const phone = width < 768;
      const dialog = page.getByRole('dialog');
      await checkActions(dialog, 'Close', phone);
      await dialog.getByRole('link', { name: 'Connect account' }).click();
      await expect(dialog).toBeHidden();
      const provider = page.getByRole('button', { name: /Google Cloud/ });
      await provider.click();
      const detail = page.getByRole('dialog', { name: 'Connect Google Cloud' });
      const file = page.getByLabel('Service account key');
      const connect = page.getByRole('button', { name: 'Connect', exact: true });
      await expect(file).toBeVisible();
      await expect(connect).toBeDisabled();
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      if (width === 320) {
        const selected = detail.getByRole('heading', { name: 'Connect Google Cloud', exact: true }).filter({ visible: true });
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
      await expect(detail).not.toContainText('fixture-only');
      await checkActions(detail, 'Connect', phone);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
      await page.screenshot({ path: info.outputPath('actions.png'), scale: 'css', animations: 'disabled' });
      await file.setInputFiles([]);
      await expect(filename).toHaveCount(0);
      await expect(connect).toBeDisabled();
      await detail.getByRole('button', { name: 'Close', exact: true }).click();
      await expect(detail).toBeHidden();
      await expect(provider).toBeVisible();
      expect(writes()).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
