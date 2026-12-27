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
  const inventory = page.locator('.devices-workspace .inventory');
  const atlas = page.locator('.devices-workspace .atlas');
  for (const pane of [inventory, atlas]) {
    await expect(pane).toBeInViewport({ ratio: 1 });
    await expect.poll(() => pane.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
  }
  const logs = page.getByRole('region', { name: 'Logs' });
  await expect(logs.getByRole('button', { name: 'Expand' })).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath('returned.png'), animations: 'disabled', scale: 'css' });
  const vnc = inventory.getByRole('button', { name: 'VNC to mac-mini' });
  const location = atlas.getByRole('button', { name: 'Set location', exact: true });
  const world = atlas.getByRole('button', { name: 'World', exact: true });
  for (const control of [location, vnc, world]) {
    await control.click({ trial: true });
    await expect(control).toBeInViewport({ ratio: 1 });
  }
  await expect(inventory.getByRole('link', { name: 'mac-mini', exact: true }).first()).toBeInViewport({ ratio: 1 });
  await expect(surface).toBeInViewport();
  await page.screenshot({ path: test.info().outputPath('rows.png'), animations: 'disabled', scale: 'css' });
  await atlas.getByRole('link', { name: /OpenStreetMap/ }).click({ trial: true });
  await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Settings' }).click({ trial: true });
  await page.evaluate(() => { document.documentElement.style.removeProperty('font-size'); });
  await page.setViewportSize({ width: 1280, height: 720 });
  await expect(surface).toBeInViewport({ ratio: 1 });
  await location.click({ trial: true });
  await vnc.click({ trial: true });
  expect(watch.pageErrors).toEqual([]);
});

test('DEV-003: without WebGL, manual coordinates and device navigation remain available', async ({ page, watch }, info) => {
  await page.setViewportSize({ width: 800, height: 900 });
  await page.addInitScript(() => {
    Reflect.deleteProperty(window, 'WebGL2RenderingContext');
    localStorage.setItem('anima.palette', 'nord');
    localStorage.setItem('anima.theme', 'dark');
  });
  await page.goto('/devices');
  const message = page.getByRole('status').filter({ hasText: 'The 3D map could not load. Devices are still available.' });
  await expect(message).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole('group', { name: '3D device map' }).locator('canvas')).toHaveCount(0);
  for (const name of ['Zoom in', 'Zoom out']) await expect(page.getByRole('button', { name, exact: true })).toBeDisabled();
  const device = page.getByRole('link', { name: 'nas', exact: true }).first();
  await expect(device).toBeVisible();
  await page.screenshot({ path: info.outputPath('unavailable.png'), animations: 'disabled', scale: 'css' });
  const editor = page.getByRole('button', { name: 'Set location', exact: true });
  await editor.press('Enter');
  await page.getByLabel('Device', { exact: true }).selectOption({ label: 'mac-mini' });
  await expect(page.getByRole('button', { name: 'Pick on map' })).toHaveCount(0);
  await page.getByLabel('Location name').fill('Lab');
  await page.getByLabel('Latitude').fill('53.35');
  await page.getByLabel('Longitude').fill('-6.26');
  const save = page.getByRole('button', { name: 'Save to hub' });
  await expect(save).toBeEnabled();
  await save.focus();
  await expect(save).toBeFocused();
  await expect(save).toBeInViewport({ ratio: 1 });
  await expect.poll(() => save.evaluate(node => {
    const box = node.getBoundingClientRect();
    return [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
      node.contains(document.elementFromPoint(box.x + x * box.width, box.y + y * box.height))));
  })).toBe(true);
  await page.screenshot({ path: info.outputPath('manual.png'), animations: 'disabled', scale: 'css' });
  const form = page.locator('form').filter({ has: page.getByLabel('Longitude') });
  const credits = page.locator('.atlas-foot');
  await expect.poll(async () => {
    const [panel, footer] = await Promise.all([form.boundingBox(), credits.boundingBox()]);
    return panel && footer && panel.y + panel.height <= footer.y;
  }).toBe(true);
  await editor.press('Enter');
  await device.press('Enter');
  await expect(page).toHaveURL(/\/devices\/.+/);
  await page.goBack();
  await expect(message).toBeInViewport({ ratio: 1 });
  await expect(device).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});
