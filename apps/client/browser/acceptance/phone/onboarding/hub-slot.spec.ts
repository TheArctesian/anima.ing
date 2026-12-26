import { expect, test } from '../../../test-hub';
import { standInShell } from '../../../design/shell';
import { HUB_HOST, HUB_ORIGIN } from '../../../synthetic/access';

test.use({
  hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

for (const [width, height, theme] of [[320, 568, 'dark'], [390, 844, 'light']] as const) {
  test(`MOB-018 MOB-037: read the unavailable hub and retry after cancelling an edit at ${width}px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(standInShell, { origin: HUB_ORIGIN, port: 1234, linkKey: 'synthetic' });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.routeWebSocket(url => url.pathname === '/graphql', socket => socket.close({ code: 1006, reason: 'Gone' }));
    await page.goto('/sign-in');
    const note = page.getByRole('status').filter({ hasText: "Can't reach " + HUB_HOST });
    await expect(note).toBeVisible({ timeout: 5000 });
    await page.evaluate(async enlarged => {
      if (enlarged) document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    }, width === 320);
    await note.evaluate(node => node.scrollIntoView({ block: 'start' }));
    await page.screenshot({ path: info.outputPath('offline.png'), animations: 'disabled', scale: 'css' });
    const change = page.getByRole('button', { name: 'Change hub address' });
    const retry = page.getByRole('button', { name: 'Retry', exact: true });
    for (const control of [note.locator('b'), change, retry]) {
      await expect(control).toBeInViewport({ ratio: 0.99 });
      expect(await control.evaluate(node => node.clientWidth > 0 && node.scrollWidth <= node.clientWidth + 1)).toBe(true);
    }
    for (const button of [change, retry]) {
      expect(await button.evaluate(node => {
        const box = node.getBoundingClientRect();
        const slot = node.closest('.slot')?.getBoundingClientRect();
        return slot && box.width >= 44 && box.height >= 44 && box.left >= slot.left && box.right <= slot.right;
      })).toBe(true);
    }
    await change.tap();
    const address = page.getByRole('textbox', { name: 'Hub address' });
    await expect(address).toBeFocused();
    await expect(address).toHaveValue(HUB_ORIGIN);
    await address.fill('invalid hub');
    await address.press('Escape');
    await expect(change).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(retry).toBeFocused();
    await expect(retry).toBeInViewport({ ratio: 0.99 });
    expect(await page.evaluate(() => localStorage.getItem('anima.hubAddress'))).toBe(HUB_ORIGIN);
    await Promise.all([page.waitForEvent('domcontentloaded'), retry.tap()]);
    await expect(note).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
}
