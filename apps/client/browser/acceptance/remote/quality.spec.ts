import { onOperations } from '../../gallery/steps';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true });

for (const [width, height, scale] of [[800, 600, 200], [1280, 800, 100]] as const) {
  test('RA-067: inspect and dismiss session quality at ' + String(width) + 'px', async ({ page, watch, hub }, info) => {
    await page.setViewportSize({ width, height });
    await page.goto('/devices');
    await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
    const session = page.getByRole('region', { name: 'VNC session on mac-mini' });
    await expect(session.locator('[data-display] canvas').first()).toBeVisible();
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = String(size) + '%';
      await document.fonts.ready;
    }, scale);
    const trigger = session.locator('button[title^="Session quality:"]');
    const panel = session.getByRole('region', { name: 'Session quality' });
    const toolbar = session.locator('.toolbar');
    expect(await toolbar.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await expect(trigger).toBeInViewport({ ratio: 0.99 });
    await trigger.press('Enter');
    await expect(panel).toBeVisible();
    await expect(trigger).toHaveAttribute('aria-expanded', 'true');
    await expect(panel).toBeFocused();
    await expect.poll(() => panel.evaluate(el => getComputedStyle(el).opacity)).toBe('1');
    await page.screenshot({ path: info.outputPath('quality.png'), scale: 'css', animations: 'disabled' });
    await expect(panel).toBeInViewport({ ratio: 0.99 });
    expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await page.setViewportSize({ width: width + 100, height });
    await expect.poll(() => panel.evaluate(el => {
      const bounds = el.closest('.toolbar')?.getBoundingClientRect();
      const box = el.getBoundingClientRect();
      return bounds && box.left >= bounds.left && box.right <= bounds.right && box.bottom <= innerHeight;
    })).toBe(true);
    await expect(panel).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(panel).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(trigger).not.toHaveAttribute('aria-controls');
    await trigger.click();
    await expect(panel).toBeVisible();
    await session.getByRole('button', { name: 'Keys', exact: true }).click();
    await expect(panel).toHaveCount(0);
    await expect(session.getByRole('menu', { name: 'Keys' })).toBeVisible();
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('TRL-005: inspect relay checks by keyboard without moving the remote display', async ({ page, hub, watch }, info) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  // First session id assigned by the synthetic StartSession resolver.
  const node = {
    id: '0190a000-0000-7000-8014-000000000100', deviceId: null,
    quality: { path: 'RELAYED', network: 'LINK', relay: 'workshop', deviceRoundTripMs: null },
  };
  await onOperations(page, ['LiveSessionRoutes'], route =>
    route.fulfill({ json: { data: { sessions: { edges: [{ node }] } } } }));
  await page.goto('/devices');
  await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
  const session = page.getByRole('region', { name: 'VNC session on mac-mini' });
  const display = session.locator('[data-display] canvas').first();
  await expect(display).toBeVisible();
  await expect(session.getByRole('status').filter({ hasText: 'through the relay workshop' })).toBeVisible();
  await page.evaluate(async () => { await document.fonts.ready; });
  const frame = await display.boundingBox();
  const trigger = session.getByRole('button', { name: 'What to check' });
  await expect(trigger).toHaveAttribute('aria-expanded', 'false');
  await trigger.press('Enter');
  const checks = session.getByRole('list', { name: 'What to check' });
  await expect(checks).toContainText('UDP traffic of the link');
  await expect(checks.getByRole('listitem')).toHaveCount(4);
  await expect(trigger).toHaveAttribute('aria-expanded', 'true');
  await expect.poll(() => checks.evaluate(el => getComputedStyle(el).opacity)).toBe('1');
  await expect(checks).toBeInViewport({ ratio: 1 });
  expect(await display.boundingBox()).toEqual(frame);
  await page.screenshot({ path: info.outputPath('relay-checks.png'), scale: 'css', animations: 'disabled' });
  await trigger.press('Enter');
  await expect(checks).toHaveCount(0);
  await session.getByRole('button', { name: 'Dismiss message' }).press('Enter');
  await expect(trigger).toHaveCount(0);
  await expect(session.locator('button[title^="Session quality:"]')).toBeVisible();
  expect(await display.boundingBox()).toEqual(frame);
  expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
  expect(hub.recording.foreignRequests).toBe(0);
  expect(watch.pageErrors).toEqual([]);
});
