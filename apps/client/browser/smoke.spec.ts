import { expect, test } from './test-hub';
import { createHash } from 'node:crypto';
import { HUB_ORIGIN } from './synthetic/access';
import type { Locator } from '@playwright/test';
import { instruction } from './synthetic/tunnels';

const FIXTURE_DEVICES = ['win-desktop', 'win-legacy', 'mac-mini', 'gpu-box', 'nas'];

test.describe('signed in', () => {
  test.use({ signedIn: true });

  test('MV-001: the device list shows the fixture devices, with the K7 headers and no other origin', async ({ page, hub, watch }) => {
    const response = await page.goto(`${HUB_ORIGIN}/devices`);
    for (const name of FIXTURE_DEVICES) await expect(page.getByText(name, { exact: true }).first()).toBeVisible();

    const headers = response?.headers() ?? {};
    expect(headers['content-security-policy']).toContain("script-src 'self' 'sha256-");
    expect(headers['content-security-policy']).toContain("connect-src 'self' wss://hub.anima.ing");
    expect(headers['x-content-type-options']).toBe('nosniff');
    expect(headers['referrer-policy']).toBe('no-referrer');
    expect(headers['cross-origin-opener-policy']).toBe('same-origin');
    expect(headers['strict-transport-security']).toBe('max-age=31536000');
    expect(headers['cache-control']).toBe('no-cache');

    // Every inline script of the built page is allowed by hash (a stale hash would block the app start).
    const inline = await page.locator('script:not([src])').evaluateAll((scripts) => scripts.map((script) => script.textContent ?? ''));
    expect(inline.length).toBeGreaterThan(0);
    for (const body of inline) {
      expect(headers['content-security-policy']).toContain(`'sha256-${createHash('sha256').update(body).digest('base64')}'`);
    }

    expect(hub.recording.foreignRequests, `foreign origins: ${hub.recording.foreignOrigins.join(', ')}`).toBe(0);
    expect(hub.recording.where({ operation: 'Devices' }).length).toBeGreaterThan(0);
    expect(watch.pageErrors).toEqual([]);
    expect(watch.consoleErrors).toEqual([]);
    expect(watch.cspViolations).toEqual([]);
  });
});

async function centerOf(locator: Locator) {
  const box = await locator.boundingBox();
  return box ? [Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2)] : null;
}

test.describe('VNC layout', () => {
  test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 900 } });

  test('the VNC sign-in prompt is centered in the window', async ({ page }) => {
    await page.routeWebSocket((url) => url.pathname === '/tunnel', (socket) => {
      socket.send(instruction('', '00000000-0000-4000-8000-000000000001'));
      socket.send(instruction('required', 'password'));
    });
    await page.goto(`${HUB_ORIGIN}/devices`);
    await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
    const dialog = page.getByRole('dialog', { name: 'Sign in to mac-mini' });
    await expect.poll(() => centerOf(dialog)).toEqual([720, 450]);
  });

  test('the portrait VNC picture fills the width automatically and can return to the centered fit', async ({ page }) => {
    await page.routeWebSocket((url) => url.pathname === '/tunnel', (socket) => {
      socket.send(instruction('', '00000000-0000-4000-8000-000000000001'));
      socket.send(instruction('size', 0, 360, 640));
      socket.send(instruction('rect', 0, 0, 0, 360, 640));
      socket.send(instruction('cfill', 12, 0, 32, 64, 96, 255));
      socket.send(instruction('sync', 1));
    });
    await page.goto(`${HUB_ORIGIN}/devices`);
    await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
    const display = page.locator('[data-display]');
    const picture = display.locator(':scope > div');
    await expect(picture).toBeVisible();
    const pane = await display.boundingBox();
    if (!pane) throw new Error('VNC display has no box');
    const fitWidth = page.getByRole('button', { name: 'Fit width' });
    await expect(fitWidth).toHaveAttribute('aria-pressed', 'true');
    await expect.poll(() => display.evaluate((element) => {
      const picture = element.firstElementChild?.getBoundingClientRect();
      return picture !== undefined && Math.abs(picture.width - element.clientWidth) < 2 &&
        Math.abs(picture.width / picture.height - 360 / 640) < 0.01 &&
        element.scrollHeight > element.clientHeight;
    })).toBe(true);

    await display.hover();
    await page.keyboard.down('Alt');
    await page.mouse.wheel(0, 300);
    await page.keyboard.up('Alt');
    await expect.poll(() => display.evaluate((element) => element.scrollTop)).toBeGreaterThan(0);

    await fitWidth.click();
    await expect(fitWidth).toHaveAttribute('aria-pressed', 'false');
    // TRL-032 starts an unscaled picture on a device pixel. An odd spare pixel stays at the end.
    const ratio = await page.evaluate(() => window.devicePixelRatio);
    const inset = (gap: number) => Math.floor(gap * ratio / 2) / ratio;
    await expect.poll(() => picture.boundingBox()).toEqual({
      x: pane.x + inset(pane.width - 360),
      y: pane.y + inset(pane.height - 640),
      width: 360, height: 640,
    });

    // Also check an exact centre when both gaps split evenly.
    await page.setViewportSize({ width: 1440 + pane.width % 2, height: 900 + pane.height % 2 });
    await expect.poll(() => centerOf(picture)).toEqual(await centerOf(display));
  });
});
