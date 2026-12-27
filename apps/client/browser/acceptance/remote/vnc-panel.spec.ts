import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';
import { instruction } from '../../synthetic/tunnels';

test.use({ signedIn: true, reducedMotion: 'reduce' });

test.beforeEach(async ({ page }) => {
  await page.routeWebSocket((url) => url.pathname === '/tunnel', (socket) => {
    socket.send(instruction('', '00000000-0000-4000-8000-000000000001'));
    socket.send(instruction('size', 0, 1280, 800));
    socket.send(instruction('rect', 0, 0, 0, 1280, 800));
    socket.send(instruction('cfill', 12, 0, 32, 64, 96, 255));
    socket.send(instruction('sync', 1));
  });
});

async function expectPanel(strip: Locator, display: Locator, bounds: { left: number; top: number; width: number; height: number }) {
  const { left, top, width, height } = bounds;
  await expect.poll(() => strip.boundingBox()).toMatchObject({ x: left, y: top, width: width - left });
  await expect.poll(() => display.evaluate(node => {
    const { x, right, bottom } = node.getBoundingClientRect();
    return [x, right, bottom];
  })).toEqual([left, width, height]);
}

test('VNC uses the entire desktop beside navigation and leaves the tab controls accessible', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`${HUB_ORIGIN}/devices`);
  const main = page.locator('main[data-shell-shift]');
  const padding = () => main.evaluate((node) => getComputedStyle(node).padding);
  const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
  await expect(connect).toBeVisible();
  const original = await padding();
  await connect.click();
  const strip = page.getByRole('tablist', { name: 'Sessions' });
  const display = page.locator('[data-display]');
  await expect(display.locator(':scope > div')).toBeVisible();
  for (const [mode, width] of [['overlay', 1440], ['frameless', 1024], ['overlay', 1024]] as const) {
    if (mode === 'frameless') {
      // Model the titlebar marker left by Code when its page stays mounted behind the session.
      await main.locator('.pages[inert]').evaluate((pages) => {
        const band = document.createElement('div');
        band.dataset.codeBand = '';
        pages.append(band);
      });
    }
    await page.setViewportSize({ width, height: 900 });
    await page.evaluate((value) => { document.documentElement.dataset.titlebar = value; }, mode);
    const left = await page.locator('#main-nav').evaluate((nav) => nav.getBoundingClientRect().right);
    const top = mode === 'overlay' ? 0 : await main.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize) * 2);
    await expectPanel(strip, display, { left, top, width, height: 900 });
    await page.screenshot({ path: test.info().outputPath(`vnc-${mode}-${width}.png`), animations: 'disabled', scale: 'css' });
  }
  const keys = page.getByRole('button', { name: 'Keys', exact: true });
  await keys.press('ArrowDown');
  const menu = page.getByRole('menu', { name: 'Keys' });
  await expect(menu.getByRole('menuitem').first()).toBeFocused();
  await expect(menu.getByRole('menuitem').first().locator('kbd')).toHaveText(['Ctrl', 'Alt', 'Delete']);
  await expect(menu).toBeInViewport({ ratio: 0.99 });
  await page.screenshot({ path: test.info().outputPath('vnc-keys.png'), animations: 'disabled', scale: 'css' });
  await page.keyboard.press('Escape');
  await expect(keys).toBeFocused();
  await strip.getByTitle('Close mac-mini VNC session').click();
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(connect).toBeVisible();
  await expect.poll(padding).toBe(original);
});

test('VNC fills the 768px desktop beside a collapsed sidebar and restores Devices on close', async ({ page }, info) => {
  const width = 768;
  const height = 768;
  await page.setViewportSize({ width, height });
  await page.goto(`${HUB_ORIGIN}/devices`);
  await page.evaluate(() => { document.documentElement.dataset.titlebar = 'overlay'; });
  await page.getByRole('button', { name: 'Collapse sidebar' }).click();
  const expand = page.getByRole('button', { name: 'Expand sidebar' });
  await expect(expand).toBeVisible();
  const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
  await expect(connect).toBeVisible();
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  const edge = () => nav.evaluate(node => node.getBoundingClientRect().right);
  const left = await edge();
  const padding = () => page.locator('main[data-shell-shift]').evaluate(node => getComputedStyle(node).padding);
  const original = await padding();
  expect(original).not.toBe('0px');
  const add = page.getByRole('button', { name: 'Add device', exact: true });
  await expect(add).toBeVisible();
  const position = await add.boundingBox();
  await connect.click();
  const strip = page.getByRole('tablist', { name: 'Sessions' });
  const display = page.locator('[data-display]');
  await expect(display.locator(':scope > div')).toBeVisible();
  await expectPanel(strip, display, { left, top: 0, width, height });
  const close = strip.getByTitle('Close mac-mini VNC session');
  await expect(close).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: info.outputPath('vnc-collapsed-768.png'), animations: 'disabled', scale: 'css' });
  await close.click();
  await expect(connect).toBeVisible();
  await expect(expand).toBeVisible();
  await expect.poll(edge).toBe(left);
  await expect.poll(padding).toBe(original);
  await expect.poll(() => add.boundingBox()).toEqual(position);
  await page.screenshot({ path: info.outputPath('devices-restored-768.png'), animations: 'disabled', scale: 'css' });
});
