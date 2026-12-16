import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../screens';

const drives = [
  { name: 'nvme0n1', kind: 'NVME', sizeBytes: 10000, mounted: true, mounts: [{path: '/', percent: 80, sizeBytes: 10000, usedBytes: 8000}] },
  { name: 'sda', kind: 'HDD', sizeBytes: 10000, mounted: true, mounts: [{path: '/mnt/media', percent: 41}] },
];

test.beforeEach(async ({ context, page }) => {
  const hub = await installSyntheticHub(context, {
    fixtures: (loaded) => ({
      ...loaded,
      extensionsOn: ['projects'],
      devices: loaded.devices.map(device => ({ ...device, storage: { drives, report: { sampledAt:'2026-12-16T00:00:00Z',dockerMount:'/',folders:[{path:'/cache',mount:'/',bytes:3000}] } } })),
    }),
  });
  await hub.signIn();
  await page.setViewportSize({ width: 1440, height: 940 });
});

test('MET-003: a keyboard pin carries the device and time to the full log', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}`);
  await page.getByRole('slider', { name: 'Inspect resource history' }).press('ArrowLeft');
  await page.getByRole('link', { name: 'View logs' }).click();
  await expect(page.getByRole('button', { name: /Clear interval/ })).toBeVisible();
  expect(new URL(page.url()).searchParams.get('device')).toBe(DEVICE_IDS.gpuBox);
});

test('MET-029: changing mounts clears the previous capacity when only percent is known', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}`);
  await page.getByRole('button', { name: /Explore storage/ }).click();
  await expect(page.getByRole('group', { name: 'Space allocation' })).toBeVisible();
  await expect(page.getByRole('button', { name: '/cache', exact:true })).toBeVisible();
  await expect(page.getByText('Docker data mount · /')).toBeVisible();
  await page.getByRole('button', { name: /sda .*media/ }).click();
  await expect(page.getByText(/Capacity breakdown unavailable/)).toBeVisible();
  await expect(page.getByRole('group', { name: 'Space allocation' })).toHaveCount(0);
});

test('PRO-001: the grid opens History and Back restores the chosen layout', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/projects`);
  await page.getByRole('link', { name: 'anima', exact: true }).first().click();
  await expect(page).toHaveURL(/projects\/anima\?tab=history/);
  await page.goBack();
  await expect(page.getByRole('link', { name: 'anima', exact: true }).first()).toBeVisible();
});

test('LOG-009: selecting a loaded event opens its details and pauses follow', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/logs`);
  await page.getByRole('button', { name: 'Sign-in refused' }).first().click();
  await expect(page.locator('aside strong', { hasText: 'Sign-in refused' })).toBeVisible();
  await expect(page.getByRole('button', { name: /Paused/ })).toBeVisible();
});

test('UI-009: the Storage panel and capacity table fit a narrow device', async ({ page }) => {
  await page.setViewportSize({ width: 430, height: 850 });
  await page.goto(`${HUB_ORIGIN}/devices/${DEVICE_IDS.gpuBox}?tab=storage`);
  await expect(page.getByRole('group', { name: 'Space allocation' })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(430);
});

test('LOG-009: complete totals drive interval selection independently of the row limit',async ({page}) => {
  const start='2026-12-10T00:00:00.000Z';
  const end='2026-12-10T01:00:00.000Z';
  await page.route('**/graphql',async route => {
    const body = route.request().postDataJSON() as { query?:string };
    if (!body.query?.includes('query IntervalCounts')) return route.fallback();
    await route.fulfill({json:{data:{events:{timeline:[{start,end,error:510,warning:5,info:1}]}}}});
  });
  await page.goto(HUB_ORIGIN+'/logs');
  await expect(page.getByText('516 events')).toBeVisible();
  const interval = page.waitForRequest(request => request.url().endsWith('/graphql') && request.postData()?.includes(end) === true);
  await page.getByRole('button',{name:/510 errors/}).click();
  expect((await interval).postDataJSON()).toMatchObject({variables:{filter:{since:start,until:end}}});
});
