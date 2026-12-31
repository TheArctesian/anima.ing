import { expect, test } from '../../test-hub';
import { openDevices } from '../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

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
    const panes = page.locator('.panes > [role="tabpanel"]');
    await expect(panes).toHaveCount(2);
    await expect(panes.first()).toHaveAttribute('inert', '');
    await vnc.press('ArrowLeft');
    await expect(ssh).toBeFocused();
    await expect(vnc).toHaveAttribute('aria-selected', 'true');
    await ssh.press('Enter');
    await expect(terminal).toBeVisible();
    await expect(panes.last()).toHaveAttribute('inert', '');
    await expect(panes.first()).not.toHaveAttribute('inert');
    await page.screenshot({ path: info.outputPath('tabs.png'), scale: 'css', animations: 'disabled' });
    const close = tabs.locator('[data-slot]').first().locator('.close');
    await expect.poll(() => close.evaluate(el => {
      const box = el.getBoundingClientRect();
      return el.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
    })).toBe(true);
    for (const tab of [ssh, vnc]) {
      expect(await tab.locator('.name').evaluate(el => el.clientWidth >= parseFloat(getComputedStyle(el).fontSize) * 2)).toBe(true);
      expect(await tab.evaluate(el => el.scrollHeight <= el.clientHeight)).toBe(true);
    }
    await ssh.press('ArrowRight');
    await expect(vnc).toBeFocused();
    await vnc.press('Enter');
    await expect(remote).toBeVisible();
    await vnc.press('Delete');
    await expect(vnc).toHaveCount(0);
    await expect(ssh).toBeFocused();
    await expect(panes).toHaveCount(1);
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(2);
    expect(watch.pageErrors).toEqual([]);
  });
}
