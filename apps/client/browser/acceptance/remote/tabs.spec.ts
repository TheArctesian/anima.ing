import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { openDevices } from '../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function expectCloseTarget(tab: Locator) {
  const close = tab.locator('..').locator('.close');
  await expect(close).toBeInViewport({ ratio: 0.99 });
  await expect.poll(() => close.evaluate(el => {
    const box = el.getBoundingClientRect();
    return el.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
}

async function expectVncEdges(remote: Locator, width: number) {
  const left = await remote.page().locator('#main-nav').evaluate(nav => nav.getBoundingClientRect().right);
  await expect.poll(() => remote.locator('[data-display]').evaluate(node => {
    const box = node.getBoundingClientRect();
    return [box.left, box.right, box.bottom];
  })).toEqual([left, width, 800]);
}

for (const [width, scale] of [[800, 200], [1280, 100]] as const) {
  test('D-11: switch between SSH and VNC by keyboard at ' + String(width) + 'px', async ({ page, hub, watch }, info) => {
    await page.setViewportSize({ width, height: 800 });
    await openDevices(page);
    await page.getByRole('button', { name: 'SSH to gpu-box' }).click();
    const terminal = page.getByRole('group', { name: 'Terminal of gpu-box' });
    await expect(terminal).toBeVisible();
    await page.getByRole('link', { name: 'Devices', exact: true }).click();
    await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
    const remote = page.getByRole('region', { name: 'VNC session on mac-mini' });
    await expect(remote.locator('[data-display] canvas').first()).toBeVisible();
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = String(size) + '%';
      await document.fonts.ready;
    }, scale);
    const tabs = page.getByRole('tablist', { name: 'Sessions' });
    const ssh = tabs.getByRole('tab', { name: /gpu-box/ });
    const vnc = tabs.getByRole('tab', { name: /mac-mini/ });
    const main = page.locator('main[data-shell-shift]');
    const padding = () => main.evaluate(node => getComputedStyle(node).padding);
    await expectVncEdges(remote, width);
    const panes = page.locator('.panes > [role="tabpanel"]');
    await expect(panes).toHaveCount(2);
    await expect(panes.first()).toHaveAttribute('inert', '');
    await expectCloseTarget(vnc);
    await vnc.press('ArrowLeft');
    await expect(ssh).toBeFocused();
    await expect(vnc).toHaveAttribute('aria-selected', 'true');
    await ssh.press('Enter');
    await expect(terminal).toBeVisible();
    await expect(panes.last()).toHaveAttribute('inert', '');
    const sshPadding = await padding();
    expect(await main.evaluate(node => parseFloat(getComputedStyle(node).paddingInlineStart))).toBeGreaterThan(0);
    await expect(panes.first()).not.toHaveAttribute('inert');
    await page.screenshot({ path: info.outputPath('tabs.png'), scale: 'css', animations: 'disabled' });
    await expectCloseTarget(ssh);
    for (const tab of [ssh, vnc]) {
      expect(await tab.locator('.name').evaluate(el => el.clientWidth >= parseFloat(getComputedStyle(el).fontSize) * 2)).toBe(true);
      expect(await tab.evaluate(el => el.scrollHeight <= el.clientHeight)).toBe(true);
    }
    await ssh.press('ArrowRight');
    await expect(vnc).toBeFocused();
    await vnc.press('Enter');
    await expect(remote).toBeVisible();
    await expectVncEdges(remote, width);
    await page.screenshot({ path: info.outputPath('returned-vnc.png'), scale: 'css', animations: 'disabled' });
    await expectCloseTarget(vnc);
    await vnc.press('Delete');
    await expect(vnc).toHaveCount(0);
    await expect(ssh).toBeFocused();
    await expect(panes).toHaveCount(1);
    await expect.poll(padding).toBe(sshPadding);
    await expect(terminal).toBeVisible();
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(2);
    expect(watch.pageErrors).toEqual([]);
  });
}
