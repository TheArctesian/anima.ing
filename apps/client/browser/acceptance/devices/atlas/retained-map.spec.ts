import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 720 } });

test('DEV-003: a retained device map waits for visible space after a phone resize', async ({ page, hub, watch }) => {
  await page.goto('/devices');
  const surface = page.locator('.atlas-surface');
  const canvas = surface.locator('canvas');
  const fallback = page.locator('.atlas-unavailable');
  await expect(surface).toBeVisible();
  const zoomIn = page.getByRole('button', { name: 'Zoom in', exact: true });
  const zoomOut = page.getByRole('button', { name: 'Zoom out', exact: true });
  await expect.poll(async () => await fallback.isVisible() || (await canvas.isVisible() && await zoomIn.isEnabled())).toBe(true);
  const rendered = !await fallback.isVisible();
  const initial = await (rendered ? canvas : fallback).elementHandle();
  const nas = page.getByRole('link', { name: 'nas', exact: true }).first();
  await nas.click();
  await expect(surface).toBeHidden();
  await page.goBack();
  await expect(surface).toBeVisible();
  expect(await (rendered ? canvas : fallback).evaluate((node, first) => node === first, initial)).toBe(true);
  await nas.click();
  await expect(surface).toBeHidden();
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(surface).toHaveCount(0);
  await page.setViewportSize({ width: 1280, height: 720 });
  await expect(surface).toHaveCount(1);
  await expect(surface).toBeHidden();
  // The module has already loaded. Give the hidden workspace time to settle.
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await page.screenshot({ fullPage: true, animations: 'disabled' });
  await expect(canvas).toHaveCount(0);
  await expect(fallback).toHaveCount(0);
  await page.goBack();
  await expect(surface).toBeVisible();
  if (rendered) {
    await expect(canvas).toBeVisible();
    await expect(zoomIn).toBeEnabled();
    await expect(zoomOut).toBeEnabled();
    await zoomOut.click();
    await expect(zoomOut).toBeDisabled();
    await zoomIn.click();
    await expect(zoomOut).toBeEnabled();
    await expect(fallback).toHaveCount(0);
  } else {
    await expect(fallback).toBeVisible();
  }
  await expect(nas).toBeVisible();
  await page.screenshot({ path: test.info().outputPath('restored.png'), animations: 'disabled', scale: 'css' });
  expect(hub.recording.where({ operation: 'Devices' })).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});

test('DEV-003: opening VNC and enlarging text keeps the covered map camera valid', async ({ page, watch }) => {
  await page.setViewportSize({ width: 800, height: 600 });
  await page.goto('/devices');
  const surface = page.locator('.atlas-surface');
  await expect(surface).toBeVisible();
  await expect(surface.locator('canvas').or(page.locator('.atlas-unavailable'))).toBeVisible();
  await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
  await expect(page.locator('[data-display] canvas').first()).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await page.screenshot({ path: test.info().outputPath('covered.png'), animations: 'disabled' });
  await page.locator('[role="tablist"]').getByTitle('Close mac-mini VNC session').click();
  await expect(surface).toBeVisible();
  await page.screenshot({ path: test.info().outputPath('returned.png'), animations: 'disabled' });
  expect(watch.pageErrors).toEqual([]);
});
