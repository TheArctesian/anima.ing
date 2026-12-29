import type { Locator, Page } from '@playwright/test';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({
  userAgent: 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36',
  hasTouch: true,
  reducedMotion: 'reduce',
});

const preference = 'anima.share-machine-position.' + HUB_ORIGIN;
const device = DEVICE_IDS.macMini;

// Saved consent must still be revocable when the link can no longer identify this phone.
async function installDisconnectedPhone(page: Page, theme: string): Promise<void> {
  await page.addInitScript(({ origin, token, theme, device, preference }) => {
    localStorage.setItem('anima.hubAddress', origin);
    localStorage.setItem('anima.theme', theme);
    if (!sessionStorage.getItem('sharingCalls')) {
      localStorage.setItem(preference, device);
      sessionStorage.setItem('sharingCalls', '[]');
    }
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      invoke: async (name: string, args?: { origin: string; sharing?: [string, boolean] }) => {
        if (name === 'access_token_read') return token;
        if (name === 'link_status') return { joined: false };
        if (name === 'mobile_metrics_push' && args?.sharing) {
          const calls = JSON.parse(sessionStorage.getItem('sharingCalls') ?? '[]') as unknown[];
          calls.push([args.origin, ...args.sharing]);
          sessionStorage.setItem('sharingCalls', JSON.stringify(calls));
        }
        return null;
      },
    });
  }, { origin: HUB_ORIGIN, token: BEARER_TOKEN, theme, device, preference });
}

async function expectVisibleFocus(control: Locator): Promise<void> {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    return {
      visible: node.matches(':focus-visible') && style.outlineStyle !== 'none' && ring > 0,
      clear: nav && nav.bottom <= innerHeight && box.bottom + ring <= nav.top && box.top >= ring
        && box.left >= ring && box.right + ring <= innerWidth,
      reachable: node.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2)),
    };
  })).toEqual({ visible: true, clear: true, reachable: true });
}

async function expectSharingRow(sharing: Locator): Promise<void> {
  await expect.poll(() => sharing.evaluate(node => {
    const label = node.closest('label')?.getBoundingClientRect();
    const status = document.getElementById(node.getAttribute('aria-describedby') ?? '')?.getBoundingClientRect();
    const head = document.querySelector('.phone-devices-head')?.getBoundingClientRect();
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    function hasTouchTarget(row: DOMRect, box: DOMRect): boolean {
      return row.height >= 44 && row.width >= 44 && box.width >= 20 && box.height >= 20;
    }
    return !!(label && status && head && nav && hasTouchTarget(label, node.getBoundingClientRect())
      && label.top >= head.bottom + 4
      && status.top > label.bottom && status.bottom <= nav.top);
  })).toBe(true);
}

for (const [width, height, theme] of [[320, 568, 'dark'], [390, 844, 'light']] as const) {
  test(`DS-14: revoke saved phone location sharing without a device link at ${width}px`, async ({ page, hub, watch }, info) => {
    await page.setViewportSize({ width, height });
    await installDisconnectedPhone(page, theme);
    await page.goto('/devices');
    const devices = page.getByRole('list', { name: 'Devices', exact: true });
    const sharing = page.getByRole('checkbox', { name: 'Share this device’s precise location with the hub including in the background' });
    const calls = () => page.evaluate(() => JSON.parse(sessionStorage.getItem('sharingCalls') ?? '[]') as unknown[]);
    const saved = () => page.evaluate(key => localStorage.getItem(key), preference);
    await expect(devices).toBeVisible();
    await expect(sharing).toBeChecked();
    await expect(page.getByText('Sharing while the system allows background updates.')).toBeVisible();
    expect(await calls()).toEqual([[HUB_ORIGIN, device, true]]);
    await page.evaluate(() => document.fonts.ready);
    await page.getByRole('searchbox', { name: 'Search by name' }).tap();
    const option = process.platform === 'darwin' && page.context().browser()?.browserType().name() === 'webkit';
    for (let step = 0; step < 10 && !await sharing.evaluate(node => node === document.activeElement); step++) {
      await page.keyboard.press(option ? 'Alt+Tab' : 'Tab');
    }
    await page.screenshot({ path: info.outputPath('sharing.png'), animations: 'disabled', scale: 'css' });
    await expectVisibleFocus(sharing);
    await expectSharingRow(sharing);
    if (width === 320) await sharing.tap();
    else await page.getByText('Share this device’s precise location with the hub including in the background', { exact: true }).tap();
    await expect(sharing).toHaveCount(0);
    const feedback = page.getByRole('status').filter({ hasText: 'Saved location sharing preference cleared.' });
    await expect(feedback).toBeFocused();
    await expect(feedback).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('stopped.png'), animations: 'disabled', scale: 'css' });
    await expect.poll(saved).toBeNull();
    const expected = [[HUB_ORIGIN, device, true], [HUB_ORIGIN, device, false]];
    await expect.poll(calls).toEqual(expected);
    await page.reload();
    await expect(devices).toBeVisible();
    await expect(sharing).toHaveCount(0);
    await expect(page.locator('#main-nav')).toBeInViewport({ ratio: 0.99 });
    expect(await saved()).toBeNull();
    expect(await calls()).toEqual(expected);
    await page.screenshot({ path: info.outputPath('revoked.png'), animations: 'disabled', scale: 'css' });
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
