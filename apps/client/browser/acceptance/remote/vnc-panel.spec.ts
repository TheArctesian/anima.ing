import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';
import { instruction } from '../../synthetic/tunnels';

test.use({ signedIn: true, reducedMotion: 'reduce' });

test('VNC uses the entire desktop beside navigation and leaves the tab controls accessible', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.routeWebSocket((url) => url.pathname === '/tunnel', (socket) => {
    socket.send(instruction('', '00000000-0000-4000-8000-000000000001'));
    socket.send(instruction('size', 0, 1280, 800));
    socket.send(instruction('rect', 0, 0, 0, 1280, 800));
    socket.send(instruction('cfill', 12, 0, 32, 64, 96, 255));
    socket.send(instruction('sync', 1));
  });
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
    await expect.poll(() => strip.boundingBox()).toMatchObject({ x: left, y: top, width: width - left });
    await expect.poll(() => display.evaluate((node) => {
      const { x, right, bottom } = node.getBoundingClientRect();
      return [x, right, bottom];
    })).toEqual([left, width, 900]);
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
