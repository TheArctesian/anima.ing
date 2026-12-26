import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', colorScheme: 'dark' });

function refuseNextThemeWrite() {
  const write = Storage.prototype.setItem;
  Storage.prototype.setItem = function (key, value) {
    if (key === 'anima.theme') {
      Storage.prototype.setItem = write;
      throw new DOMException('Storage full', 'QuotaExceededError');
    }
    write.call(this, key, value);
  };
}

for (const [width, height] of [[320, 640], [390, 844]] as const) {
  test(`UI-005 MOB-010: phone theme survives a refused write, retry and system changes at ${width}px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height });
    await page.goto('/settings#settings-appearance');
    const group = page.getByRole('radiogroup', { name: 'Theme', exact: true });
    const dark = group.getByRole('radio', { name: 'Dark' });
    const light = group.getByRole('radio', { name: 'Light' });
    const system = group.getByRole('radio', { name: 'System' });
    const warning = page.getByRole('alert').filter({ hasText: 'Not saved on this device' });
    const root = page.locator('html');
    const ink = () => group.evaluate(node => getComputedStyle(node).color);
    const saved = () => page.evaluate(() => localStorage.getItem('anima.theme'));
    const position = async () => {
      await group.evaluate(async (node, enlarged) => {
        if (enlarged) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
        node.scrollIntoView({ block: 'center' });
      }, width === 320);
      await expect(group).toBeInViewport({ ratio: 0.99 });
    };
    await expect(dark).toBeChecked();
    await position();
    const darkInk = await ink();
    const original = await saved();
    await page.evaluate(refuseNextThemeWrite);
    await light.tap();
    await expect(light).toBeChecked();
    await expect(root).toHaveAttribute('data-theme', 'light');
    await expect(warning).toBeVisible();
    expect(await saved()).toBe(original);
    await expect.poll(ink).not.toBe(darkInk);
    const lightInk = await ink();
    // Wait for the previous screen to fade out before scrolling the warning into view.
    await page.waitForFunction(() => !CSS.supports('selector(:active-view-transition)') || !document.querySelector(':active-view-transition'));
    await warning.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await page.screenshot({ scale: 'css', animations: 'disabled', path: info.outputPath('unsaved.png') });
    expect(await warning.evaluate(node => {
      const bar = document.querySelector('#main-nav');
      return bar && node.getBoundingClientRect().bottom <= bar.getBoundingClientRect().top;
    })).toBe(true);
    await expect(warning).toBeInViewport({ ratio: 0.99 });
    expect(await warning.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
    await light.press(width === 320 ? 'ArrowDown' : 'ArrowRight');
    await expect(system).toBeChecked();
    await expect(system).toBeFocused();
    await expect(warning).toHaveCount(0);
    await expect.poll(saved).toBe('system');
    await page.reload();
    await expect(system).toBeChecked();
    await position();
    await expect.poll(ink).toBe(darkInk);
    await page.screenshot({ scale: 'css', animations: 'disabled', path: info.outputPath('restored.png') });
    await page.emulateMedia({ colorScheme: 'light' });
    await expect.poll(ink).toBe(lightInk);
    await expect(system).toBeChecked();
    await expect(root).toHaveAttribute('data-theme', 'system');
    await page.screenshot({ scale: 'css', animations: 'disabled', path: info.outputPath('system-light.png') });
    expect(watch.pageErrors).toEqual([]);
  });
}
