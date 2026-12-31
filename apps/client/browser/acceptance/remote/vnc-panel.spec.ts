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
  await expect(strip).toHaveAttribute('data-tauri-drag-region', '');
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

for (const [state, message] of [
  ['paste-off', 'Paste to the device is off.'],
  ['unanswered', 'Copy and paste are off: the hub did not answer.'],
] as const) {
  test('RA-033: show the whole VNC policy at 768px, ' + state, async ({ page }, info) => {
    await page.setViewportSize({ width: 768, height: 768 });
    if (state === 'unanswered') {
      await page.addInitScript(() => localStorage.setItem('anima.theme', 'light'));
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (!query.includes('query DeviceTransfer')) return route.fallback();
        await route.fulfill({ json: { errors: [{ message: 'Policy unavailable' }] } });
      });
    }
    await page.goto('/devices');
    await page.evaluate(() => { document.documentElement.dataset.titlebar = 'overlay'; });
    await page.getByRole('button', { name: 'Collapse sidebar' }).click();
    await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
    const bar = page.locator('[data-vnc-tools]');
    const policy = bar.locator('[data-policy]');
    const layout = bar.getByText('Display layout unavailable', { exact: true });
    await expect(policy).toHaveText(message);
    await expect(policy).toHaveAttribute('title', message);
    await expect(layout).toHaveAttribute('title', 'The remote session did not report its monitor layout.');
    await page.evaluate(() => document.fonts.ready);
    const display = page.locator('[data-display]');
    await expect(display).toBeVisible();
    const top = await display.evaluate(el => el.getBoundingClientRect().top);
    for (const mode of ['collapsed', 'expanded']) {
      if (mode === 'expanded') await page.getByRole('button', { name: 'Expand sidebar' }).click();
      await expect(bar.getByRole('button', { name: 'Session quality' })).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath(mode + '.png'), scale: 'css', animations: 'disabled' });
      for (const item of [policy, layout]) {
        await expect(item).toBeInViewport({ ratio: 1 });
        expect(await item.evaluate(el => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true);
      }
      await expect(bar.getByRole('button', { name: 'Fit width' })).toBeInViewport({ ratio: 1 });
      const keys = bar.getByRole('button', { name: 'Keys', exact: true });
      await keys.press('ArrowDown');
      await expect(bar.getByRole('menuitem').first()).toBeFocused();
      await page.keyboard.press('Escape');
      await expect(keys).toBeFocused();
      expect((await display.boundingBox())?.y).toBe(top);
    }
    await page.setViewportSize({ width: 1024, height: 768 });
    await expect(bar.getByText('Fit width', { exact: true })).toBeVisible();
    expect((await display.boundingBox())?.y).toBe(top);
  });
}
