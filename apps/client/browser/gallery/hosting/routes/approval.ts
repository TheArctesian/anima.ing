import { expect, type Page } from '@playwright/test';

export async function checkApprovalFocus(page: Page, label: string): Promise<void> {
  const approval = page.getByRole('button', { name: label, exact: true });
  await page.getByLabel('Authenticator code').press('Tab');
  await expect(approval).toBeFocused();
  await expect(approval).toBeInViewport({ ratio: 1 });
  await expect.poll(() => approval.evaluate((button) => {
    const { left, width, bottom } = button.getBoundingClientRect();
    return button.contains(document.elementFromPoint(left + width / 2, bottom - 2));
  })).toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
}
