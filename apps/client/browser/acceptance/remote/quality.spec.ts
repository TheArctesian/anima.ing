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
