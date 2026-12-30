import type { Page } from '@playwright/test';
import { POOL_ANSWER } from '../../src/lib/hosted/usage/usage.fixture';
import { HUB_ORIGIN } from '../synthetic/access';
import { expect, test } from '../test-hub';

test.use({ signedIn: true });

const PARTS = [{ part: 'hub', hub: 'h2', always_on: true, percent: 60 }, { part: 'compute', always_on: false, percent: 25 }];

async function openWith(page: Page, budget: object): Promise<void> {
  await page.addInitScript((origin) => { localStorage.setItem('anima.hostedHub', origin); }, HUB_ORIGIN);
  await page.route('**/_door/usage', (route) => route.fulfill({ json: { ...POOL_ANSWER, budget: { ...POOL_ANSWER.budget, ...budget } } }));
  await page.goto('/devices');
}

for (const collapsed of [false, true]) {
  test(`HM-T72: the panel opens inside the window from the ${collapsed ? 'narrow' : 'wide'} bar and leaves with the pointer`, async ({ page }) => {
    await openWith(page, { used_percent: 85, warning: 80, parts: PARTS });
    const nav = page.getByRole('navigation', { name: 'Main', exact: true });
    if (collapsed) await nav.getByRole('button', { name: 'Collapse sidebar' }).click();
    const meter = nav.getByRole('button', { name: 'Monthly usage: 85% used' });
    const panel = page.getByRole('group', { name: 'Monthly usage' });
    await expect(panel).toBeHidden();
    await meter.hover();
    await expect(panel).toBeInViewport({ ratio: 1 });
    await expect(panel).toContainText(/Extra hubs\s*60%\s*Compute\s*25%/);
    await page.screenshot({ path: test.info().outputPath('meter.png'), animations: 'disabled' });
    await panel.hover();
    await page.waitForTimeout(400);
    await expect(panel).toBeVisible();
    await page.mouse.move(900, 100);
    await expect(panel).toBeHidden();
  });
}

test('HM-T72 NAV-005: the keyboard opens the panel, and Plan and billing goes to Settings', async ({ page }) => {
  await openWith(page, { state: 'paused', used_percent: 100, warning: 100, parts: PARTS });
  await page.getByRole('button', { name: 'Monthly usage: All used' }).press('Enter');
  const link = page.getByRole('group', { name: 'Monthly usage' }).getByRole('link', { name: 'Plan and billing' });
  await expect(link).toBeFocused();
  await page.screenshot({ path: test.info().outputPath('meter.png'), animations: 'disabled' });
  await link.press('Enter');
  await expect(page).toHaveURL(/\/settings#settings-billing$/);
});
