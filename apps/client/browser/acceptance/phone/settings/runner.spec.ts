import type { Page } from '@playwright/test';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
  hasTouch: true,
});

async function installIOSCapabilities(page: Page, theme: string): Promise<void> {
  await page.addInitScript(({ origin, token, theme }) => {
    localStorage.setItem('anima.hubAddress', origin);
    localStorage.setItem('anima.theme', theme);
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    let reads = 0;
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      invoke: async (name: string) => {
        if (name === 'access_token_read') return token;
        if (name === 'link_status') return { joined: false };
        if (name !== 'runner_capabilities_read') return null;
        reads += 1;
        if (reads === 1) throw new Error('Bridge unavailable');
        if (reads === 3) return { schemaVersion: 2, platform: 'ios', thermal: 'invalid' };
        return {
          schemaVersion: 1, platform: 'ios', simulated: true, osVersion: '18.0',
          observedAt: reads === 2 ? '2026-04-02T10:45:00Z' : '2026-04-02T10:46:00Z',
          charging: 'charging', thermal: reads === 2 ? 'nominal' : 'fair',
          foreground: true, lowPowerMode: false, logicalCPUCount: 6, activeCPUCount: 6,
          physicalMemoryBytes: 4 * 1024 ** 3, availableProcessBytes: 512 * 1024 ** 2,
        };
      },
    });
  }, { origin: HUB_ORIGIN, token: BEARER_TOKEN, theme });
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [600, 'dark']] as const) {
  test(`DS-14: iOS Runner retains a valid report after a failed refresh at ${width}px`, async ({ page, watch }) => {
    await page.setViewportSize({ width, height: width === 600 ? 844 : 640 });
    await page.emulateMedia({ reducedMotion: theme === 'dark' ? 'reduce' : 'no-preference' });
    await installIOSCapabilities(page, theme);

    await page.goto('/settings#settings-runner');
    const panel = page.locator('section[aria-labelledby="settings-runner"]');
    const read = panel.getByRole('button', { name: 'Read capabilities' });
    const refresh = panel.getByRole('button', { name: 'Refresh' });
    const technical = panel.getByText('Technical report', { exact: true });
    await expect(read).toBeVisible();
    await page.evaluate(async doubled => {
      if (doubled) document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    }, width === 600);
    await expect(panel.getByText('Server workloads')).toHaveCount(0);
    await expect.poll(() => read.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    await read.tap();
    await expect(panel.getByRole('alert')).toContainText('Could not read this device’s capabilities');
    await expect(technical).toHaveCount(0);
    await page.screenshot({ path: test.info().outputPath('unavailable.png'), animations: 'disabled', scale: 'css' });
    await read.tap();
    await expect(panel.getByRole('status')).toHaveText('Capability report ready.');
    await expect(panel.getByText('512 MiB')).toBeVisible();
    await expect(panel.getByText('Unavailable', { exact: true })).toBeVisible();
    await expect.poll(() => refresh.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    await refresh.tap();
    await expect(panel.getByRole('alert')).toHaveText('Could not refresh. Showing the last report.');
    await expect(panel.locator('time')).toHaveAttribute('datetime', '2026-04-02T10:45:00Z');
    await expect(panel.getByText('nominal', { exact: true })).toBeVisible();
    const alert = panel.getByRole('alert');
    await alert.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await expect(alert).toBeInViewport({ ratio: 1 });
    const end = await alert.evaluate(node => node.getBoundingClientRect().bottom);
    expect(end).toBeLessThanOrEqual(await page.locator('#main-nav').evaluate(node => node.getBoundingClientRect().top));
    await page.screenshot({ path: test.info().outputPath('retained.png'), animations: 'disabled', scale: 'css' });
    await technical.press('Enter');
    const details = panel.locator('pre');
    await expect(details).toBeVisible();
    await expect(details).toContainText('"thermal": "nominal"');
    expect(await details.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await refresh.tap();
    await expect(panel.getByRole('status')).toHaveText('Capability report refreshed.');
    await expect(panel.getByRole('alert')).toBeEmpty();
    await expect(panel.locator('time')).toHaveAttribute('datetime', '2026-04-02T10:46:00Z');
    await expect(details).toContainText('"thermal": "fair"');
    await technical.press('Space');
    await expect(details).toBeHidden();
    expect(watch.pageErrors).toEqual([]);
  });
}
