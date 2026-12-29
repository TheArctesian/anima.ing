import { expect, test } from '../../../test-hub';
import { onOperations } from '../../../gallery/steps';
import { readings } from '../fixtures/readings';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

for (const [width, theme, move] of [[800, 'light', false], [390, 'dark', true]] as const) {
  test(`HSE-024: preserve keyboard focus when a resource read recovers at ${width}px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    const successes = await readings(page, 'current');
    let requests = 0;
    let resume!: () => void;
    const held = new Promise<void>(resolve => { resume = resolve; });
    await onOperations(page, ['ContainersWithUsage'], async route => {
      if (++requests === 1) {
        await route.fulfill({ json: { errors: [{ message: 'Resource read failed.', extensions: { code: 'CONFLICT' } }] } });
        return;
      }
      await held;
      await route.fallback();
    });
    await page.goto('/hosting');
    const row = page.getByRole('button', { name: 'mosaic on atlas', exact: true });
    const usage = page.getByRole('button', { name: 'Resource use', exact: true });
    const overview = page.getByRole('region', { name: 'Overview' });
    const total = overview.getByRole('link', { name: /Applications running/ });
    const retry = overview.getByRole('button', { name: 'Read again' });
    await expect(row).toBeVisible();
    await usage.press('Space');
    await overview.getByText(/thing.*to check/).press('Enter');
    await expect(retry).toBeVisible();
    const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await page.keyboard.press(tab);
    await expect(retry).toBeFocused();
    await expect(retry).toHaveCSS('outline-style', 'solid');
    await page.screenshot({ path: info.outputPath('failure.png'), scale: 'css' });
    try {
      await retry.press('Enter');
      await expect.poll(() => requests).toBe(2);
      await expect(retry).toHaveCount(0);
      await expect(total).toBeFocused();
      await expect(total).toHaveCSS('outline-style', 'solid');
      if (move) await usage.focus();
    } finally {
      resume();
    }
    await expect(row).toBeVisible();
    await expect(usage).toHaveAttribute('aria-pressed', 'true');
    const table = page.getByRole('table', { name: 'Applications across machines' });
    await expect(table.getByText('127.5 %', { exact: true }).filter({ visible: true })).toHaveCount(1);
    await expect(table.getByText('1.0 GiB', { exact: true }).filter({ visible: true })).toHaveCount(1);
    await page.screenshot({ path: info.outputPath('recovered.png'), scale: 'css' });
    await expect(move ? usage : total).toBeFocused();
    expect(successes()).toBe(1);
    expect(requests).toBe(2);
    expect(watch.pageErrors).toEqual([]);
  });
}
