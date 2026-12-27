import type { Locator, Page } from '@playwright/test';
import { ENTRIES } from '../../../../src/lib/catalogue/fixtures/entries';
import { standInShell } from '../../../design/shell';
import { onOperations } from '../../../gallery/steps';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const hardware = {
  id: 'workstation', model: 'owned', region: 'home', arch: 'amd64', cpu: 4, memory_mib: 8192,
  disk_gib: 40, stock: 'available', capabilities: ['gpu'], monthly_usd_cents: null,
};
const offers = [
  { ...hardware, id: 'rented', model: 'byoc', region: 'eu-west-1', monthly_usd_cents: 925 },
  { ...hardware, id: 'managed', model: 'managed', region: 'excluded-region' },
  hardware,
  { ...hardware, id: 'offline', region: 'offline-region', stock: 'unavailable' },
];

async function catalogue(page: Page) {
  const needs = { memoryMib: 4096, diskGib: 20, gpu: 'REQUIRED', gpuMemoryMib: null };
  const catalogueEntries = ENTRIES.map(entry => ({ ...entry, needs, paidHosting: null }));
  await onOperations(page, ['CatalogueEntries'], route => route.fulfill({ json: { data: { catalogueEntries } } }));
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: { data: {
    devices: { edges: [], pageInfo: { hasNextPage: false, endCursor: null } },
  } } }));
  await page.goto('/hosting/catalogue');
  await expect(page.getByRole('button', { name: 'View jellyfin recipe' })).toBeVisible();
}

async function discovery(page: Page) {
  const reads: unknown[] = [];
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await page.exposeFunction('syntheticCloudPlaces', async (command: string, args: unknown) => {
    reads.push({ command, args });
    if (reads.length === 1) return { version: 1, reason: 'observed', can_order: true, offers };
    if (reads.length === 2) await pending;
    return { version: 1, can_order: false, reason: reads.length === 4 ? 'plan_ineligible' : 'observed',
      offers: reads.length === 2 ? offers : [] };
  });
  await page.evaluate(() => {
    type Invoke = (command: string, args: unknown) => Promise<unknown>;
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: Invoke };
    const original = shell.invoke;
    const synthetic = Reflect.get(window, 'syntheticCloudPlaces') as Invoke;
    shell.invoke = (command, args) => command.startsWith('cloud_') ? synthetic(command, args) : original(command, args);
  });
  return { reads, release };
}

async function capture(panel: Locator, name: string) {
  await panel.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await panel.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
  expect(await panel.evaluate(node => node.scrollWidth - node.clientWidth)).toBe(0);
}

async function focusRing(button: Locator) {
  await expect(button).toBeFocused();
  expect(await button.evaluate(node => {
    const box = node.getBoundingClientRect();
    const panel = node.closest('section')?.getBoundingClientRect();
    const style = getComputedStyle(node);
    const outset = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    return panel && box.left - outset >= panel.left && box.right + outset <= panel.right;
  })).toBe(true);
}

for (const [width, theme] of [[1280, 'dark'], [1280, 'light'], [800, 'dark']] as const) {
  const large = width === 800;
  test.describe('H196 ' + String(width) + ' ' + theme, () => {
    test.use({ viewport: { width, height: 900 } });
    test('retry desktop discovery without enabling orders or losing keyboard focus', async ({ page, watch }) => {
      await page.addInitScript(standInShell, { origin: HUB_ORIGIN, port: 1234, linkKey: 'synthetic', token: BEARER_TOKEN });
      await page.addInitScript(settings => {
        localStorage.setItem('anima.theme', settings.theme);
        if (settings.large) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, { theme, large });
      await catalogue(page);
      const { reads, release } = await discovery(page);
      await page.getByRole('button', { name: 'View jellyfin recipe' }).press('Enter');
      const panel = page.getByRole('region', { name: 'Run in the cloud' });
      const refresh = panel.getByRole('button', { name: 'Refresh' });
      const order = panel.getByRole('button', { name: 'Order' });
      const status = panel.getByRole('status');
      await expect(status).toContainText('Could not read cloud places.');
      await expect(panel.getByRole('list')).toHaveCount(0);
      await page.evaluate(async enlarged => {
        if (enlarged) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, large);
      await capture(panel, 'failed');
      try {
        await refresh.press('Enter');
        await expect(status).toHaveText('Checking cloud places…');
        await expect(refresh).toBeDisabled();
        await expect(refresh).toHaveAttribute('aria-busy', 'true');
        await page.keyboard.press('Enter');
        await capture(panel, 'pending');
        expect(reads).toHaveLength(2);
        await focusRing(refresh);
      } finally {
        release();
      }
      await expect(panel.getByRole('heading', { level: 5 })).toHaveText(['Your hardware', 'Connected cloud']);
      await expect(panel).toContainText('USD 9.25/month estimated');
      await expect(panel).not.toContainText('excluded-region');
      await expect(refresh).toBeFocused();
      await panel.getByText('2 left out').press('Enter');
      await expect(panel).toContainText('Nobody read the licence');
      await expect(panel).toContainText('Out of stock.');
      await expect(order).toBeDisabled();
      await expect(order).toHaveAccessibleDescription(/Ordering a machine/);
      await order.press('Enter');
      await capture(panel, 'offers');
      await focusRing(order);
      await refresh.press('Enter');
      await expect(status).toContainText('No cloud place can take this application.');
      await expect(panel.getByRole('list')).toHaveCount(0);
      await refresh.press('Enter');
      await expect(status).toContainText('This account plan does not include cloud places.');
      await capture(panel, 'denied');
      expect(reads).toEqual(Array(4).fill({ command: 'cloud_hub_apps', args: { needs: { min_memory_mib: 4096, min_disk_gib: 20, gpu: true } } }));
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('H196 the browser keeps desktop cloud discovery out of the recipe', async ({ page, watch }) => {
  await catalogue(page);
  await page.getByRole('button', { name: 'View jellyfin recipe' }).press('Enter');
  await expect(page.getByRole('heading', { name: 'Recipe', exact: true })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Run in the cloud' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Order', exact: true })).toHaveCount(0);
  expect(watch.pageErrors).toEqual([]);
});
