import { BEARER_TOKEN } from './synthetic/access';
import { expect, test } from './test-hub';

test.use({ signedIn: true });

test('LINK-EXIT-CLOUD: the Extensions grid opens the VPN globe without activating a paid provider', async ({ page }, info) => {
  await page.setViewportSize({ width: 1280, height: 820 });
  await page.route('**/graphql', async (route) => {
    const request = route.request().postDataJSON() as { query: string };
    if (!request.query.includes('LinkDevices')) return route.fallback();
    const linkDevices = ['Studio Mac', 'Home server', 'Office workstation', 'Media server'].map((name, index) => ({
      name, key: 'peer' + index, fingerprint: 'fp' + index, streams: 0, address: '192.0.2.' + (index + 1),
      lastPresent: new Date().toISOString(),
    }));
    await route.fulfill({ status:200, contentType:'application/graphql-response+json', body:JSON.stringify({data:{linkDevices}}) });
  });
  await page.goto('/settings');
  const link = page.locator('a[href="/extensions"]').first();
  await expect(link).toBeVisible();
  await page.evaluate((token) => {
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_INTERNALS__', { invoke: async (command: string) => {
      if (command === 'access_token_read') return token;
      if (command === 'link_status') return { joined: true, state: 'up', publicKey: 'desktop' };
      if (command === 'link_exit') return { action: 'stop', value: '' };
      if (command === 'cloud_hub_vpn') return { version: 1, reason: 'capacity_unconfigured' };
      throw new Error('unexpected command');
    } });
  }, BEARER_TOKEN);
  await link.click();
  await expect(page.locator('.rows.grid')).toContainText('System VPN');
  await page.getByRole('heading', {name:'Extensions'}).waitFor();
  await page.evaluate(async () => { await document.fonts.ready; });
  await page.waitForFunction(() => Number(getComputedStyle(document.querySelector('h1')?.parentElement?.parentElement ?? document.body).opacity) > 0.99);
  await page.screenshot({ path: info.outputPath('extensions.png'), animations:'disabled' });
  await page.getByRole('button', { name: 'Open VPN' }).click();
  await expect(page.locator('.exit-scroll')).toContainText('Studio Mac');
  await expect(page.locator('.atlas')).toBeVisible();
  await expect(page.locator('.exit-panel.material-panel')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Hide map' })).toBeVisible();
  await page.locator('.atlas .pin, .atlas .fallback').first().waitFor({state:'attached'});
  if (await page.locator('.atlas .pin').count()) {
    await expect(page.locator('.atlas .pin')).toHaveCount(33);
    await page.waitForLoadState('networkidle');
    // Let the map worker finish the local geography layer before capturing the globe.
    await page.evaluate(async () => {
      for (let frame = 0; frame < 45; frame++) await new Promise<void>((done) => requestAnimationFrame(() => done()));
    });
  }
  await page.screenshot({ path: info.outputPath('globe.png') });
  await page.getByRole('button', { name: 'Hide map' }).click();
  await expect(page.locator('.atlas')).toHaveCount(0);
  await page.getByRole('button', { name: 'Show map' }).click();
  await expect(page.locator('.atlas')).toBeVisible();
  await page.setViewportSize({ width: 630, height: 790 });
  await page.getByRole('button', { name: 'Locations', exact: true }).click();
  await expect(page.locator('.exit-scroll')).toContainText('Managed VPN capacity');
  await expect(page.locator('.exit-scroll')).not.toContainText('Vultr');
  await page.screenshot({ path: info.outputPath('locations.png') });
});
