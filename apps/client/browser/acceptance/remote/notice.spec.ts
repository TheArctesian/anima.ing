import { expect, test } from '../../test-hub';

const PHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 26_7 like Mac OS X) AppleWebKit/605.1.15';
/** Five calm seconds, then four slow ones (RA-070). */
const UNSTABLE_AFTER_MS = 20_000;

/** Longer than a bad round trip to the hub. */
const SLOW_PING_MS = 300;

for (const [width, height] of [[1280, 800], [844, 390], [390, 844]] as const) {
  const touch = width !== 1280;
  test.describe(`Unstable connection at ${String(width)}x${String(height)}`, () => {
    test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: touch, viewport: { width, height } });

    test('RA-070: the notice is a toast at the bottom right, and the session bar stays in use', async ({ page, hub, watch }, info) => {
      hub.slowPings(SLOW_PING_MS);
      if (touch) await page.addInitScript(agent => { Object.defineProperty(navigator, 'userAgent', { get: () => agent }); }, PHONE);
      await page.goto('/devices');
      await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
      const session = page.getByRole('region', { name: 'VNC session on mac-mini' });
      await expect(session.locator('[data-display] canvas').first()).toBeVisible();
      const notice = page.locator('.toasts').getByRole('status').filter({ hasText: 'The connection is unstable' });
      await expect(notice).toBeVisible({ timeout: UNSTABLE_AFTER_MS });
      await expect(notice).toBeInViewport({ ratio: 1 });
      await expect(page.locator('.toasts')).toHaveCSS('opacity', '1');
      await page.screenshot({ path: info.outputPath('unstable.png'), scale: 'css', animations: 'disabled' });

      const panel = await page.locator('.toasts').boundingBox();
      const bar = await session.locator('.toolbar').boundingBox();
      if (panel === null || bar === null) throw new Error('The toast or the bar has no box');
      expect(panel.x + panel.width).toBeGreaterThan(width - 32);
      expect(panel.y >= bar.y + bar.height || panel.y + panel.height <= bar.y).toBe(true);

      const keys = session.getByRole('button', { name: /^(Keys|Session menu)$/ });
      await keys.click();
      await expect(session.getByRole('menu', { name: 'Keys' })).toBeVisible();
      await page.keyboard.press('Escape');
      await notice.getByRole('button', { name: 'Close' }).click();
      await expect(notice).toBeHidden();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
