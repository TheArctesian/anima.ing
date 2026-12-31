import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true });

test('HSE-012: Hosting fits a small phone, its tools are large enough, and the choice opens each section', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto(`${HUB_ORIGIN}/hosting`);
  const section = page.getByRole('combobox', { name: 'Hosting section' });
  await expect(section).toHaveValue('/hosting');
  const tools = page.getByRole('toolbar').locator('button:not([role="radio"]), a, select, input');
  await expect(tools.first()).toBeVisible();
  const heights = await tools.evaluateAll((all) => all.map((tool) => tool.getBoundingClientRect().height));
  expect(Math.min(...heights)).toBeGreaterThanOrEqual(44);
  for (const path of ['/hosting', '/hosting/machines', '/hosting/storage', '/hosting/routes']) {
    if (path !== '/hosting') await section.selectOption(path);
    await expect(page).toHaveURL(new RegExp(`${path}$`, 'u'));
    await expect(section).toHaveValue(path);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  }
});
