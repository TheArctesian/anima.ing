import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { openDevices } from '../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function openPair(page: Page, width: number) {
  await page.setViewportSize({ width, height: 800 });
  await openDevices(page);
  await page.getByRole('button', { name: 'SSH to gpu-box' }).click();
  const terminal = page.getByRole('group', { name: 'Terminal of gpu-box' });
  await expect(terminal).toBeVisible();
  await page.getByRole('link', { name: 'Devices', exact: true }).click();
  const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
  await expect(connect).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await connect.click();
  const remote = page.getByRole('region', { name: 'VNC session on mac-mini' });
  await expect(remote.locator('[data-display] canvas').first()).toBeVisible();
  const tabs = page.getByRole('tablist', { name: 'Sessions' });
  const ssh = tabs.getByRole('tab', { name: /gpu-box/ });
  const vnc = tabs.getByRole('tab', { name: /mac-mini/ });
  await expect(vnc).toHaveAttribute('aria-selected', 'true');
  return { ssh, vnc, tabs, terminal, remote };
}

async function reachableClose(tab: Locator) {
  const slot = tab.locator('..');
  await expect(slot).toBeInViewport({ ratio: 0.99 });
  const close = slot.locator('.close');
  await expect(close).toBeInViewport({ ratio: 0.99 });
  await expect.poll(() => close.evaluate(el => {
    const box = el.getBoundingClientRect();
    return el.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  return close;
}

test('D-11: resize while the keyboard focuses VNC without activating it', async ({ page, watch }, info) => {
  const { ssh, vnc, tabs, terminal, remote } = await openPair(page, 1280);
  await vnc.press('ArrowLeft');
  await expect(ssh).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(terminal).toBeVisible();
  await ssh.press('ArrowRight');
  await expect(vnc).toBeFocused();
  await expect(vnc).toHaveAttribute('aria-selected', 'false');
  await reachableClose(vnc);
  await page.setViewportSize({ width: 800, height: 800 });
  await expect.poll(() => tabs.evaluate(node => node.scrollWidth - node.clientWidth)).toBeGreaterThan(0);
  await expect(vnc).toBeFocused();
  await expect(ssh).toHaveAttribute('aria-selected', 'true');
  await expect(terminal).toBeVisible();
  await page.screenshot({ path: info.outputPath('focused.png'), scale: 'css' });
  await reachableClose(vnc);
  await page.keyboard.press('Enter');
  await expect(remote).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

test('D-11: scroll the session strip manually and click Close after an animated opening', async ({ page, hub, watch }, info) => {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  const { ssh, vnc, tabs, terminal } = await openPair(page, 800);
  await expect.poll(() => tabs.evaluate(node => node.getAnimations({ subtree: true }).length)).toBe(0);
  await page.screenshot({ path: info.outputPath('opened.png'), scale: 'css' });
  // Keep exercising both arrows and pointer dismissal even if the initial reveal fails.
  const slot = vnc.locator('..');
  await expect.soft(slot).toBeInViewport({ ratio: 0.99 });
  await expect.soft(slot.locator('.close')).toBeInViewport({ ratio: 0.99 });
  const earlier = page.getByTitle('Earlier tabs', { exact: true });
  const later = page.getByTitle('More tabs', { exact: true });
  if (await later.isVisible()) await later.click();
  await earlier.click();
  await expect(earlier).toHaveCount(0);
  await reachableClose(ssh);
  await expect(vnc).toHaveAttribute('aria-selected', 'true');
  await later.click();
  await expect(later).toHaveCount(0);
  const close = await reachableClose(vnc);
  await page.screenshot({ path: info.outputPath('scrolled.png'), scale: 'css' });
  await close.click();
  await expect(vnc).toHaveCount(0);
  await expect(ssh).toHaveAttribute('aria-selected', 'true');
  await expect(terminal).toBeVisible();
  expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(2);
  expect(watch.pageErrors).toEqual([]);
});
