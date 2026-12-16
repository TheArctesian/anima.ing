import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import type { Fixtures } from '../../synthetic/fixtures';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

// HSE-001, HSE-010. Runs with `GALLERY_CODE_SHELL=1`.

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/', import.meta.url));
const SHOTS = [
  { name: 'hosting-1-applications', path: '/hosting', heading: 'Applications' },
  { name: 'hosting-2-catalogue', path: '/hosting/catalogue', heading: 'Catalogue' },
  { name: 'hosting-3-routes', path: '/hosting/routes', heading: 'Routes' },
  { name: 'hosting-4-machines', path: '/hosting/machines', heading: 'Machines' },
] as const;

function withMachineReadings(fixtures: Fixtures): Fixtures {
  const at = new Date(Date.now() - 45_000).toISOString();
  const readings = { at, cpuPercent: 18.5, memoryPercent: 41.2, diskPercent: 63, diskMount: '/', otherDrives: 0, vramPercent: null, vramGpu: null };
  const devices = fixtures.devices.map((device) => {
    if (device.name === 'gpu-box') return {
      ...device, metricsSource: 'DAEMON', metricsStale: true, readings,
      ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } },
    };
    if (device.name === 'build-box') return { ...device, metricsSource: 'DAEMON', metricsStale: true, readings: null };
    return device;
  });
  return { ...fixtures, devices };
}

async function opened(page: Page, path: string, settings: Record<string, string>): Promise<void> {
  await page.context().addInitScript((stored) => {
    for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  }, settings);
  await installDesktopShell(page.context(), EVERY_STATE);
  const hub = await installSyntheticHub(page.context(), path.startsWith('/hosting/machines') ? { fixtures: withMachineReadings } : {});
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}${path}`);
}

async function shot(page: Page, path: string): Promise<void> {
  await page.mouse.move(5, HEIGHT - 5);
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(400);
  await page.screenshot({ path });
}

for (const chosen of MODES.filter((mode) => !mode.dyslexic && mode.width === 1280)) {
  test.describe(`hosting-${chosen.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The pictures of the Code page are made only when asked.');
    test.use({ viewport: { width: chosen.width, height: HEIGHT }, colorScheme: chosen.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${chosen.folder}`, { recursive: true }));

    for (const each of SHOTS) {
      test(`${each.name}.png`, async ({ page }) => {
        await opened(page, each.path, storedSettings(chosen));
        await expect(page.getByRole('navigation', { name: 'Hosting sections' })).toBeVisible();
        await expect(page.getByRole('heading', { name: each.heading }).first()).toBeVisible();
        if (each.path === '/hosting/routes') await expect(page.getByRole('region', { name: 'Routes' }).getByRole('button', { name: 'Add a route' })).toBeVisible();
        if (each.path === '/hosting/machines') {
          const table = page.getByRole('table', { name: 'Machines and Hosting readiness' });
          const gpu = table.getByRole('row', { name: /gpu-box/u });
          const build = table.getByRole('row', { name: /build-box/u });
          await expect(gpu.locator('time')).toBeVisible();
          await expect(gpu.getByText('Stale metrics')).toBeVisible();
          await expect(build.getByText('No recent reading')).toBeVisible();
          const mini = table.getByRole('row', { name: /mac-mini/u });
          await expect(mini.getByRole('link', { name: 'mac-mini' })).toBeVisible();
          await expect(mini.getByRole('button', { name: 'Clean up mac-mini' })).toHaveCount(0);
          const inventory = page.getByRole('region', { name: 'Machine inventory' });
          const cleanup = gpu.getByRole('button', { name: 'Clean up gpu-box' });
          await inventory.evaluate((region) => { region.scrollLeft = region.scrollWidth; });
          await expect(cleanup).toBeInViewport({ ratio: 1 });
          await inventory.evaluate((region) => { region.scrollLeft = 0; });
        }
        await shot(page, `${FOLDER}${chosen.folder}/${each.name}.png`);
        if (each.path === '/hosting/machines') {
          await page.getByRole('link', { name: 'gpu-box', exact: true }).click();
          const heading = page.getByRole('heading', { name: 'gpu-box', exact: true });
          await expect(heading).toBeVisible();
          await expect(page.getByRole('link', { name: 'Device page' })).toHaveAttribute('href', /\/devices\/0190a000-0000-7000-8012-000000000004$/u);
          await expect(page.getByText('Stale metrics')).toBeVisible();
          await shot(page, `${FOLDER}${chosen.folder}/hosting-4-machine-detail.png`);
          await page.setViewportSize({ width: 390, height: HEIGHT });
          await expect(page.getByText('Stale metrics')).toBeInViewport();
          await shot(page, `${FOLDER}${chosen.folder}/hosting-4-machine-detail-narrow.png`);
        }
      });
    }

    test('hosting-5-settings-index.png', async ({ page }) => {
      await opened(page, '/settings#routes', storedSettings(chosen));
      await expect(page).toHaveURL(/\/hosting\/routes$/);
      await page.goto(`${HUB_ORIGIN}/settings`);
      await expect(page.getByRole('link', { name: 'Routes in Hosting' })).toHaveCount(0);
      await page.getByRole('searchbox', { name: 'Search settings' }).fill('Routes');
      await expect(page.getByRole('link', { name: 'Routes in Hosting' })).toHaveAttribute('href', '/hosting/routes');
      await shot(page, `${FOLDER}${chosen.folder}/hosting-5-settings-index.png`);
    });
  });
}

async function expectHostingEdges(page: Page, width: number): Promise<void> {
  await page.setViewportSize({ width, height: HEIGHT });
  const sections = page.getByRole('navigation', { name: 'Hosting sections' });
  await expect.poll(() => sections.evaluate((nav) => {
    const globalEdge = document.querySelector('#main-nav')?.getBoundingClientRect().right;
    const pageEdge = document.querySelector('[data-section="hosting-applications"]')?.getBoundingClientRect().right;
    return {
      touching: nav.getBoundingClientRect().left === globalEdge,
      gutter: pageEdge === undefined ? null : document.documentElement.clientWidth - pageEdge,
    };
  })).toEqual({ touching: true, gutter: 20 });
}

// The empty Routes state holds the action inside the section (HSE-021).
for (const chosen of MODES.filter((mode) => !mode.dyslexic && mode.width === 1280)) {
  const folder = chosen.folder.replace('1280', '1440');
  test.describe(`hosting-wide-${folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The pictures of the Code page are made only when asked.');
    test.use({ viewport: { width: 1440, height: HEIGHT }, colorScheme: chosen.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${folder}`, { recursive: true }));

    test('Hosting keeps the sidebars together beyond the centered page width', async ({ page }) => {
      await opened(page, '/hosting', storedSettings(chosen));
      const sections = page.getByRole('navigation', { name: 'Hosting sections' });
      await expect(sections).toBeVisible();
      for (const width of [1440, 1920, 2560]) await expectHostingEdges(page, width);
      await sections.getByRole('button', { name: 'Collapse Hosting sidebar' }).click();
      await expectHostingEdges(page, 2560);
      await page.getByRole('button', { name: 'Collapse sidebar', exact: true }).click();
      await expectHostingEdges(page, 1920);
      await sections.getByRole('button', { name: 'Expand Hosting sidebar' }).click();
      await expectHostingEdges(page, 1920);
    });

    test('hosting-6-routes-wide.png', async ({ page }) => {
      await opened(page, '/hosting/routes', storedSettings(chosen));
      const routes = page.getByRole('region', { name: 'Routes' });
      await expect(routes.getByRole('button', { name: 'Add a route' })).toBeInViewport({ ratio: 1 });
      const gutter = await routes.evaluate((section) => document.documentElement.clientWidth - section.getBoundingClientRect().right);
      expect(gutter).toBe(20);
      await shot(page, `${FOLDER}${folder}/hosting-6-routes-wide.png`);
    });
  });
}

test('H148 keeps the current model destination when a phone menu closes after resizing', async ({ page }) => {
  test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Run with the synthetic shell.');
  const mode = MODES.find((item) => item.width === 1280 && !item.dyslexic);
  if (mode === undefined) throw new Error('No desktop gallery mode');
  await page.setViewportSize({ width: mode.width, height: HEIGHT });
  await opened(page, '/hosting/library', storedSettings(mode));
  const nav = page.getByRole('navigation', { name: 'Hosting sections' });
  await nav.getByRole('button', { name: 'Collapse Hosting sidebar' }).click();
  await page.setViewportSize({ width: 320, height: HEIGHT });
  const menu = nav.getByRole('button', { name: 'Hosting menu' });
  await menu.press('Enter');
  await expect(nav.getByRole('link')).toHaveCount(8);
  await nav.getByRole('button', { name: 'Model sections' }).press('Enter');
  await menu.press('Space');
  await expect(nav.getByRole('link')).toHaveCount(1);
  await expect(nav.getByRole('link', { name: 'Library' })).toHaveAttribute('aria-current', 'page');
  await page.setViewportSize({ width: mode.width, height: HEIGHT });
  await expect(nav.getByRole('button', { name: 'Expand Hosting sidebar' })).toBeVisible();
  await expect(nav.getByRole('link', { name: 'Library' })).toBeVisible();
});
