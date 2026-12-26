import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';

const phone = 'Mozilla/5.0 (iPhone; CPU iPhone OS 26_7 like Mac OS X) AppleWebKit/605.1.15';

async function fit(control: Locator, minimum: number) {
  const box = await control.boundingBox();
  expect(box?.height).toBeGreaterThanOrEqual(minimum);
  expect(box?.width).toBeGreaterThanOrEqual(minimum);
  await expect(control).toBeInViewport({ ratio: 0.99 });
}

for (const [width, height, scale] of [[320, 568, 200], [390, 844, 100], [844, 390, 100], [1280, 800, 100]] as const) {
  const mobile = width !== 1280;
  test.describe(`Remote toolbar at ${width}x${height} and ${scale}%`, () => {
    test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: mobile, viewport: { width, height } });
    test('Keys fits and returns focus after Escape', async ({ page, hub, watch }, info) => {
      await page.addInitScript(({ agent, dark }) => {
        if (agent) Object.defineProperty(navigator, 'userAgent', { get: () => agent });
        localStorage.setItem('anima.theme', dark ? 'dark' : 'light');
        if (dark) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, { agent: mobile ? phone : '', dark: scale === 200 });
      await page.goto('/devices');
      await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
      const session = page.getByRole('region', { name: 'VNC session on mac-mini' });
      await expect(session.locator('[data-display] canvas').first()).toBeVisible();
      await page.evaluate(async size => {
        document.documentElement.style.fontSize = String(size) + '%';
        await document.fonts.ready;
      }, scale);
      const trigger = session.getByRole('button', { name: /^(Keys|Session menu)$/ });
      await expect(trigger).toBeEnabled();
      await page.screenshot({ path: info.outputPath('bar.png'), scale: 'css', animations: 'disabled' });
      if (mobile) await trigger.tap();
      else await trigger.press('ArrowDown');
      const menu = session.getByRole('menu', { name: 'Keys' });
      const items = menu.getByRole('menuitem');
      await expect(items.first()).toBeFocused();
      await expect.poll(() => menu.evaluate(el => getComputedStyle(el).opacity)).toBe('1');
      await page.screenshot({ path: info.outputPath('menu.png'), scale: 'css', animations: 'disabled' });
      await fit(trigger, mobile ? 44 : 24);
      await expect(menu).toBeInViewport({ ratio: 0.99 });
      expect(await menu.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
      await fit(items.first(), mobile ? 44 : 24);
      await page.keyboard.press('End');
      await expect(items.last()).toBeFocused();
      await fit(items.last(), mobile ? 44 : 24);
      if (mobile) {
        await page.setViewportSize({ width: height, height: width });
        await expect(menu).toBeInViewport({ ratio: 0.99 });
        await expect(items.last()).toBeFocused();
        await expect(items.last()).toBeInViewport({ ratio: 0.99 });
        expect(await menu.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
      }
      await page.keyboard.press('Escape');
      await expect(menu).toHaveCount(0);
      await expect(trigger).toBeFocused();
      if (mobile) {
        // A browser has Fit width. Only the native device-link client offers remote typing.
        await fit(session.getByRole('button', { name: 'Fit width' }), 44);
        expect(await session.locator('.toolbar').evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
        await session.getByRole('button', { name: 'Back to app' }).tap();
        await expect(session).toBeHidden();
      }
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
