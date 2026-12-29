import { openSettings } from './gallery/steps';
import { BEARER_TOKEN } from './synthetic/access';
import { expect, test } from './test-hub';

test.use({ signedIn: true });

test('PRJ-039: GitHub connection guidance and actions fit at narrow and medium widths', async ({ page }) => {
  await page.route('**/graphql', async (route) => {
    const request = route.request().postDataJSON() as { query: string };
    if (request.query.startsWith('query GithubBrowserFlow ')) {
      await route.fulfill({ json: { data: { sources: [{ key: 'github', connectPageUrl: 'https://hub.anima.ing/connect/github' }] } } });
      return;
    }
    if (request.query.startsWith('query Sources ')) {
      await route.fulfill({ json: { data: { sources: [{ key: 'github', name: 'GitHub', accounts: [] }] } } });
      return;
    }
    if (!request.query.startsWith('query GithubConnect ')) return route.fallback();
    await route.fulfill({ json: { data: { githubConnect: {
      id: 'waiting-attempt',
      phase: 'AT_GITHUB',
      startedBy: 'USER',
      expiresAt: '2026-11-13T12:55:00Z',
      pageUrl: 'https://hub.anima.ing/connect/github',
      appSlug: null,
      ownerLogin: null,
      installUrl: null,
      appSettingsUrl: null,
      failure: null,
      message: null,
      account: null,
    } } } });
  });
  await openSettings(page, 'Integrations');
  const integrations = page.getByRole('region', { name: 'Integrations' });
  await integrations.locator('.list').getByRole('button', { name: 'GitHub' }).click();
  const hint = integrations.getByText('Makes a GitHub App in your account', { exact: false });
  const waiting = integrations.getByText('Waiting for you on GitHub', { exact: false });
  const actions = ['Continue in browser', 'Cancel', 'Use key file'];

  await expect(waiting).toBeVisible();
  await page.evaluate(() => document.fonts.ready.then(() => undefined));

  for (const width of [858, 320]) {
    await page.setViewportSize({ width, height: 600 });
    const sectionBox = await integrations.boundingBox();
    const hintBox = await hint.boundingBox();
    const waitingBox = await waiting.boundingBox();
    if (sectionBox === null || hintBox === null || waitingBox === null) throw new Error('The GitHub guidance is missing.');

    expect(hintBox.y + hintBox.height).toBeLessThanOrEqual(waitingBox.y);
    for (const name of actions) {
      const button = integrations.getByRole('button', { name, exact: true });
      const box = await button.boundingBox();
      if (box === null) throw new Error(`The ${name} button is missing.`);
      expect(box.y).toBeGreaterThanOrEqual(waitingBox.y + waitingBox.height);
      expect(box.x).toBeGreaterThanOrEqual(sectionBox.x);
      expect(box.x + box.width).toBeLessThanOrEqual(sectionBox.x + sectionBox.width);
    }
  }
});

test('MOT-043: a switch follows the Reduce motion choice of Settings, also against the OS', async ({ page }) => {
  await page.route('**/graphql', async (route) => {
    const request = route.request().postDataJSON() as { query: string };
    if (!request.query.startsWith('query Extensions ')) return route.fallback();
    await route.fulfill({ json: { data: { extensions: [{ key: 'projects', name: 'Projects', built: true, fixed: false, on: false, needs: [], worksWith: [], neededBy: [] }] } } });
  });
  const choose = async (choice: 'On' | 'Off'): Promise<number> => {
    await openSettings(page, 'Appearance');
    await page.getByRole('radiogroup', { name: 'Reduce motion' }).getByRole('radio', { name: choice }).click();
    await page.goto('/extensions');
    const seconds = await page.getByRole('switch', { name: /Projects/u }).evaluate((node) => getComputedStyle(node, '::after').transitionDuration);
    return Number.parseFloat(seconds);
  };
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  expect(await choose('On')).toBe(0);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  expect(await choose('Off')).toBeGreaterThan(0);
});

async function openVpnExtensions(page: import('@playwright/test').Page): Promise<void> {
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
    Reflect.set(window, '__TAURI_INTERNALS__', { invoke: async (command: string, input?: {operation:{action:string}}) => {
      if (command === 'access_token_read') return token;
      if (command === 'link_status') return { joined: true, state: 'up', publicKey: 'desktop' };
      if (command === 'link_exit') return { action: 'stop', value: '' };
      const now = Math.floor(Date.now()/1000);
      const request = 'a'.repeat(32);
      if (command === 'cloud_hub_vpn') return {
        version:1, reason:'observed', can_order:false, expires_at:now+120,
        offers:[{id:'small',region:'sea',model:'managed',stock:'available',cpu:1,memory_mib:1024,disk_gib:25}],
        vpn_review:{selection:{request,workload:'vpn',offer:'small',revision:'r1'},expires_at:now+60,
          remove_at:now+600,maximum_usd_cents:25},
      };
      if (command === 'cloud_vpn_operation') {
        const action = input?.operation.action;
        if (action === 'provision') localStorage.setItem('starts',String(Number(localStorage.getItem('starts'))+1));
        return { version:1, request, state:action === 'terminate' ? 'retired' : 'ready', remove_at:now+600,
          target_key:'nodekey:'+'b'.repeat(64) };
      }
      throw new Error('unexpected command');
    } });
  }, BEARER_TOKEN);
  await link.click();
}

test('LINK-EXIT-CLOUD: the Extensions grid opens the VPN globe without a supplier extension', async ({ page }, info) => {
  await page.setViewportSize({ width: 1280, height: 820 });
  await openVpnExtensions(page);
  await expect(page.locator('.rows.grid')).toContainText('System VPN');
  await expect(page.locator('.rows.grid')).not.toContainText('Vultr');
  await page.getByRole('heading', {name:'Extensions'}).waitFor();
  await page.evaluate(async () => { await document.fonts.ready; });
  await page.waitForFunction(() => Number(getComputedStyle(document.querySelector('h1')?.parentElement?.parentElement ?? document.body).opacity) > 0.99);
  await page.getByRole('switch', { name: 'System VPN' }).click();
  await expect(page.locator('a[href="/vpn"]')).toBeVisible();
  await page.screenshot({ path: info.outputPath('extensions.png'), animations:'disabled' });
  await page.locator('a[href="/vpn"]').click();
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
  const press = (name: string) => page.getByRole('button', { name, exact:true }).click();
  await press('Review server');
  await expect(page.locator('.exit-scroll')).toContainText('Maximum USD $0.25');
  expect(await page.evaluate(() => localStorage.getItem('starts'))).toBeNull();
  await press('Start VPN server');
  await expect(page.locator('.exit-scroll')).toContainText('verified key');
  await expect(page.getByRole('button', {name:'Connect to server'})).toHaveCount(0);
  await press('Nodes');
  await press('Locations');
  await expect(page.locator('.exit-scroll')).toContainText('verified key');
  expect(await page.evaluate(() => localStorage.getItem('starts'))).toBe('1');
  await press('Remove server');
  await press('Confirm removal');
  await expect(page.locator('.exit-scroll')).toContainText('Server removed');
  await expect(page.locator('.exit-scroll')).not.toContainText('Vultr');
  await page.screenshot({ path: info.outputPath('locations.png') });
});
