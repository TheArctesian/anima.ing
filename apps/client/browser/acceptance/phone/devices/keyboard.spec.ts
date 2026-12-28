import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

// An icon alone cannot identify the computer about to receive the connection.
async function expectDeviceName(identity: Locator) {
  await expect.poll(() => identity.evaluate(node => {
    const label = node.getBoundingClientRect();
    const bar = document.querySelector('#main-nav')?.getBoundingClientRect();
    return bar && label.top >= 0 && label.bottom <= bar.top && node.scrollWidth <= node.clientWidth;
  })).toBe(true);
}

for (const [width, height, theme] of [[320, 568, 'dark'], [568, 320, 'light'], [390, 844, 'light']] as const) {
  test(`DS-14: keyboard from phone search to the second RDP action at ${width}px`, async ({ page, hub, watch }, info) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/devices');
    const search = page.getByRole('searchbox', { name: 'Search by name' });
    const add = page.getByRole('button', { name: 'Add device', exact: true });
    const devices = page.getByRole('list', { name: 'Devices', exact: true });
    await expect(devices).toBeVisible();
    await page.evaluate(async doubled => {
      if (doubled) document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    }, width !== 390);
    await search.tap();
    await page.keyboard.insertText('win-');
    await expect(devices.getByRole('listitem')).toHaveCount(2);
    await page.keyboard.press('Tab');
    await expect(add).toBeFocused();
    await page.keyboard.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Add device' });
    await expect(dialog).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(add).toBeFocused();
    await expect(search).toHaveValue('win-');
    await page.screenshot({ path: info.outputPath('after-cancel.png'), animations: 'disabled', scale: 'css' });
    // Follow the natural tab order. Scrolling actions into view here would mask a covered focus ring.
    for (const name of ['win-desktop', 'win-legacy']) {
      await page.keyboard.press('Tab');
      await expect(devices.getByRole('link', { name: new RegExp(name) })).toBeFocused();
      await page.keyboard.press('Tab');
      const action = devices.getByRole('button', { name: 'RDP to ' + name });
      await expect(action).toBeFocused();
      await expect(action).toHaveAttribute('title', 'RDP');
      await expect(action).toHaveText('');
      await expect(action.locator('svg')).toBeVisible();
      await expect.poll(() => action.evaluate(node => {
        const box = node.getBoundingClientRect();
        const style = getComputedStyle(node);
        const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
        const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
        return {
          visible: node.matches(':focus-visible') && style.outlineStyle !== 'none' && ring > 0,
          clear: nav && box.top >= ring && box.bottom + ring <= nav.top && box.left >= ring && box.right + ring <= innerWidth,
          reachable: box.height >= 44 && box.width >= 44 && [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
            node.contains(document.elementFromPoint(box.x + box.width * x, box.y + box.height * y)))),
        };
      })).toEqual({ visible: true, clear: true, reachable: true });
      await expectDeviceName(devices.getByText(name, { exact: true }));
      await page.screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
    }
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
    await page.keyboard.press('Space');
    await expect.poll(() => hub.recording.where({ operation: 'StartSession' }).length).toBe(1);
    await expect.poll(() => hub.recording.where({ channel: 'tunnel', operation: 'ticket accepted' }).length).toBe(1);
    const [start] = hub.recording.where({ operation: 'StartSession' });
    expect(start?.variables).toMatchObject({ input: { deviceId: DEVICE_IDS.winLegacy, protocol: 'RDP' } });
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
