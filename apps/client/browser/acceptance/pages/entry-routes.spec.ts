import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

test('NAV-004: opening the root replaces the empty route with a working Devices list', async ({ page, watch }) => {
  await page.goto('/');
  await expect(page).toHaveURL(/\/devices$/);
  await expect(page.getByRole('link', { name: 'mac-mini', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'SSH to gpu-box' }).focus();
  await expect(page.getByRole('button', { name: 'SSH to gpu-box' })).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});

test('NAV-004: a web Threads bookmark opens the Code node chooser', async ({ page, watch }) => {
  await page.goto('/threads');
  await expect(page).toHaveURL(/\/code$/);
  const code = page.getByRole('region', { name: 'Code on a node' });
  await expect(code.getByRole('combobox', { name: 'Node' })).toBeVisible();
  await expect(code.getByRole('button', { name: 'Refresh nodes' })).toBeEnabled();
  expect(watch.pageErrors).toEqual([]);
});

test.describe('Desktop shell', () => {
  test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

  test('NAV-004: a legacy Threads bookmark opens Code and supports starting a draft', async ({ page, context, watch }) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.goto(HUB_ORIGIN + '/threads');
    await expect(page).toHaveURL(/\/code$/);
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await expect(inbox).toBeVisible();
    await inbox.getByRole('button', { name: 'New thread' }).click();
    const draft = page.getByRole('textbox', { name: /message|prompt/i });
    await draft.fill('Local draft');
    await expect(draft).toHaveText('Local draft');
    expect(watch.pageErrors).toEqual([]);
  });
});

test('MOT-007: startup loads the chosen interface font before rendering Devices', async ({ page, watch }) => {
  await page.addInitScript(() => {
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    const load = FontFaceSet.prototype.load;
    FontFaceSet.prototype.load = async function (face, text) {
      const result = await load.call(this, face, text);
      if (face.includes('OpenDyslexic') && result.length > 0) {
        const early = !document.querySelector('#main-nav');
        sessionStorage.setItem('chosen-face-ready', early ? 'before navigation' : 'after navigation');
      }
      return result;
    };
  });
  await page.goto('/');
  await expect(page.getByRole('link', { name: 'mac-mini', exact: true })).toBeVisible();
  await expect(page.locator('html')).toHaveAttribute('data-font-ui', 'opendyslexic');
  expect(await page.evaluate(() => sessionStorage.getItem('chosen-face-ready'))).toBe('before navigation');
  expect(watch.pageErrors).toEqual([]);
});

test('NAV-004: the root supports keyboard entry to a device and Back restores Devices without a redirect loop', async ({ page, watch }) => {
  await page.goto('/settings#settings-appearance');
  const appearance = page.getByRole('heading', { name: 'Appearance', exact: true });
  await expect(appearance).toBeVisible();
  // The heading renders before Settings finishes its queries. Unloading then cancels them in WebKit.
  await page.waitForLoadState('networkidle');
  await page.goto('/');
  await expect(page).toHaveURL(/\/devices$/);
  const device = page.getByRole('link', { name: 'mac-mini', exact: true });
  await device.press('Enter');
  await expect(page).toHaveURL(new RegExp('/devices/' + DEVICE_IDS.macMini));
  await expect(page.getByRole('heading', { name: 'mac-mini', level: 1 })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(/\/devices$/);
  await expect(device).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(/\/settings#settings-appearance$/);
  await expect(appearance).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

test('NAV-004: Back and Forward across a Threads bookmark restore the previous device and the Code chooser', async ({ page, watch }) => {
  const previous = '/devices/' + DEVICE_IDS.macMini + '?tab=checks';
  await page.goto(previous);
  const checks = page.locator('#device-panel-checks');
  await expect(checks).toBeVisible();
  await page.goto('/threads');
  await expect(page).toHaveURL(/\/code$/);
  const node = page.getByRole('region', { name: 'Code on a node' }).getByRole('combobox', { name: 'Node' });
  await expect(node).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(HUB_ORIGIN + previous);
  await expect(checks).toBeVisible();
  await page.goForward();
  await expect(page).toHaveURL(/\/code$/);
  await node.focus();
  await expect(node).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});
