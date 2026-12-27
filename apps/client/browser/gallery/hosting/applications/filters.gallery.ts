import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

const folder = fileURLToPath(new URL('../../../../gallery-shots/ds08/', import.meta.url));

async function recover(page: Page, view: 'Applications' | 'Containers') {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/hosting`);
  await page.getByRole('radio', { name: view, exact: true }).click();
  const toolbar = page.getByRole('toolbar', { name: /^Find/ });
  const search = toolbar.getByRole('searchbox');
  const machine = toolbar.getByRole('combobox', { name: 'Machine' });
  const sort = toolbar.getByRole('combobox', { name: 'Sort' });
  await machine.selectOption({ label: 'gpu-box' });
  await sort.selectOption('state');
  await toolbar.getByRole('radio', { name: /Unmanaged/ }).click();
  await search.fill('not-in-the-inventory');
  const table = page.getByRole('table', { name: view + ' across machines' });
  await expect(table).toContainText('No matching ' + view.toLowerCase());
  await page.evaluate(() => document.fonts.ready);
  mkdirSync(folder, { recursive: true });
  await table.screenshot({ path: folder + view + '-filtered.png' });
  const clear = table.getByRole('button', { name: 'Clear filters' });
  await expect(clear).toBeVisible();
  await clear.press('Enter');
  await expect(search).toBeFocused();
  await expect(search).toHaveValue('');
  await expect(machine).toHaveValue('');
  await expect(sort).toHaveValue('state');
  await expect(toolbar.getByRole('radio', { name: /^All/ })).toBeChecked();
  await expect(page.getByRole('radio', { name: view, exact: true })).toBeChecked();
  await expect(table.getByText('gpu-box', { exact: true })).toBeVisible();
  await expect(clear).toHaveCount(0);
}

test('DS-08 clear application filters and return to search', async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 900 });
  await page.addInitScript(() => localStorage.setItem('anima.theme', 'dark'));
  await recover(page, 'Applications');
});

test('DS-08 clear container filters on a narrow screen', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.addInitScript(() => localStorage.setItem('anima.theme', 'light'));
  await recover(page, 'Containers');
});
