import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import type { Row } from '../../synthetic/fixtures';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const folder = fileURLToPath(new URL('../../../gallery-shots/code-shell/', import.meta.url));

const modes = MODES.filter((each) => !each.dyslexic);
if (!process.env['GALLERY_WIDTHS']) {
  for (const theme of ['dark', 'light'] as const) modes.push({ width: 320, theme, dyslexic: false, folder: theme + '-320' });
}

for (const mode of modes) {
  test.describe(`hosting-storage-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The pictures of the Code page are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${folder}${mode.folder}`, { recursive: true }));

    test('H104 Storage and machine Docker totals', async ({ page }) => {
      await page.context().addInitScript((stored) => {
        for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context(), {
        fixtures: (loaded) => ({
          ...loaded,
          devices: loaded.devices.map((device) => device.name === 'gpu-box'
            ? { ...device, ssh: { ...device.ssh as Row, credentialStored: true } }
            : device),
        }),
      });
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting/storage`);
      const group = page.locator('tr.group').filter({ has: page.getByRole('link', { name: 'gpu-box', exact: true }) });
      const machine = group.getByRole('link', { name: 'gpu-box', exact: true });
      const usage = group.locator('details.usage');
      await inspect(page, group, folder + mode.folder);
      await usage.getByText('Docker disk usage').click();
      await expect(usage.getByText('921.6MB')).toBeVisible();
      await expect(usage.getByText('Reclaimable 13.6MB (1%)')).toBeVisible();
      await expect(usage.getByText('Build Cache').locator('..')).toContainText('Not reported');
      await checkEstimates(usage);
      await usage.getByText('Image layers').click();
      await expect(usage.getByText('Shared 120MB')).toBeVisible();
      await expect(usage.getByText('Unique 350MB')).toBeVisible();
      await page.mouse.move(5, HEIGHT - 5);
      await page.screenshot({ animations: 'disabled', scale: 'css', path: `${folder}${mode.folder}/hosting-storage.png` });

      const review = group.getByRole('button', { name: 'Review cleanup on gpu-box' });
      await review.press('Enter');
      const dialog = page.getByRole('dialog', { name: 'Clean up gpu-box' });
      await expect(dialog.getByText('Cleanup permanently removes eligible items in the selected classes.')).toBeVisible();
      await expect(dialog.getByRole('checkbox')).toHaveCount(3);
      await dialog.getByRole('button', { name: 'Cancel' }).press('Enter');
      await expect(dialog).toBeHidden();
      const machinePath = await machine.getAttribute('href');
      await machine.click();
      await expect(page).toHaveURL(new URL(machinePath ?? '', HUB_ORIGIN).href);
      const detail = page.getByRole('region', { name: 'Volumes', exact: true }).locator('details.usage[open]');
      await expect(detail.getByText('921.6MB')).toBeVisible();
      await expect(detail.getByText('Docker disk usage')).toBeVisible();
      await detail.scrollIntoViewIfNeeded();
      await checkEstimates(detail);
      await page.mouse.move(5, HEIGHT - 5);
      await page.screenshot({ animations: 'disabled', scale: 'css', path: `${folder}${mode.folder}/hosting-storage-machine.png` });
    });
  });
}

async function inspect(page: Page, group: Locator, output: string): Promise<void> {
  const tile = group.getByRole('button', { name: /Inspect old-data on gpu-box/ });
  await expect(group).toBeVisible();
  await expect(tile).toBeVisible();
  await tile.scrollIntoViewIfNeeded();
  await tile.press('Enter');
  const details = page.getByRole('button', { name: 'Full details' });
  await expect(details).toBeVisible();
  const sheet = page.getByRole('dialog');
  if (await sheet.count()) await expect.poll(() => sheet.evaluate((node) => getComputedStyle(node).opacity)).toBe('1');
  await expect(page.getByRole('link', { name: 'Open volume details' })).toHaveAttribute('href', /volume=old-data/);
  await page.screenshot({ animations: 'disabled', scale: 'css', path: `${output}/storage-inspector.png` });
  await details.press('Enter');
  const back = page.getByRole('button', { name: 'Back to list' });
  await expect(back).toBeVisible();
  await expect(sheet).toHaveCount(0);
  await expect(page.locator('.report').getByText('Cleanup always keeps volumes', { exact: false })).toBeVisible();
  await page.screenshot({ animations: 'disabled', scale: 'css', path: `${output}/storage-full.png` });
  await back.press('Enter');
  await expect(details).toBeVisible();
  if (await sheet.count()) {
    await expect.poll(() => sheet.evaluate((node) => getComputedStyle(node).opacity)).toBe('1');
    await page.keyboard.press('Escape');
  }
  else await page.getByRole('button', { name: 'Close inspector' }).click();
  await expect(details).toBeHidden();
}

async function checkEstimates(usage: Locator): Promise<void> {
  await usage.page().evaluate(() => document.fonts.ready);
  for (const value of ['13.6MB (1%)', '1.2GB (83%)']) {
    const estimate = usage.getByText(value, { exact: true });
    await expect(estimate).toBeVisible();
    const fits = await estimate.evaluate((element) => {
      const cell = element.closest('dd');
      if (!cell) throw new Error('Expected a Docker usage definition.');
      const bounds = cell.getBoundingClientRect();
      const range = document.createRange();
      range.selectNodeContents(element);
      const parts = Array.from(range.getClientRects()).filter((rect) => rect.width > 0);
      // Every digit and unit must share a line and fit inside its column.
      return {
        oneLine: Math.max(...parts.map((rect) => rect.top)) < Math.min(...parts.map((rect) => rect.bottom)),
        inside: parts.length > 0 && parts.every((rect) => rect.left >= bounds.left && rect.right <= bounds.right),
      };
    });
    expect(fits, value).toEqual({ oneLine: true, inside: true });
  }
}
