import { expect, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';

async function showHub(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code?new`);
  await page.getByRole('button', { name: 'Choose project' }).click();
  await page.getByText('Run on the hub', { exact: true }).click();
  await expect(page.getByText('Ready · 2 of 2 slots free')).toBeVisible();
  const dialog = page.getByRole('dialog');
  expect(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
}

export const hubScreens: readonly { name: string; open: (page: Page) => Promise<void> }[] = [
  {
    name: 'phone-hub',
    open: async (page) => {
      await showHub(page);
      await page.getByRole('combobox', { name: 'Repository', exact: true }).selectOption({ index: 1 });
      await page.getByLabel('Keep workspace on hub').check();
      await expect(page.getByText(/512 MiB limit includes Git history/)).toBeVisible();
      await page.getByText('Run on the hub', { exact: true }).evaluate((node) => node.scrollIntoView());
    },
  },
  {
    name: 'phone-hub-sign-in',
    open: async (page) => {
      await showHub(page);
      await page.getByRole('button', { name: 'Codex', exact: true }).click();
      await page.getByRole('button', { name: /No sign-in on the hub/ }).click();
      await page.getByRole('button', { name: /build-box.*Copy/ }).click();
      await expect(page.getByRole('button', { name: 'Confirm copy' })).toBeVisible();
      await page.getByText('Run on the hub', { exact: true }).evaluate((node) => node.scrollIntoView());
    },
  },
];
