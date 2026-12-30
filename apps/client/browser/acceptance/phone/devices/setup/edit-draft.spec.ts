import type { Locator, Page } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../../gallery/code-phone/phone-frame';
import { installSyntheticHub } from '../../../../synthetic/synthetic-hub';
import { expect, test } from '../../../../test-hub';
import { DEVICE_IDS } from '../../../screens';

test.use({
  hasTouch: true, reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id === DEVICE_IDS.macMini ? {
          ...device, tags: ['studio', 'design', 'render'], metricsSource: 'DAEMON',
          ssh: { enabled: false, username: '', port: 22, auth: 'PASSWORD', credentialStored: false, hostKey: null },
        } : device),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function reveal(field: Locator) {
  await field.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(field).toBeInViewport({ ratio: 1 });
  await expect.poll(() => field.evaluate(node => {
    const box = node.getBoundingClientRect();
    const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    if (node.contains(hit)) return 'reachable';
    return { top: box.top, bottom: box.bottom, blocker: hit?.tagName, id: hit?.id, classes: hit?.getAttribute('class') };
  })).toBe('reachable');
}

async function capture(page: Page, state: string) {
  await page.screenshot({ path: test.info().outputPath(state + '.png'), animations: 'disabled', scale: 'css' });
}

async function preserveTags(page: Page) {
  const device = page.locator('[data-section="device-settings-device"]');
  const tags = device.getByPlaceholder('Add tag');
  await reveal(tags);
  await tags.tap();
  await tags.fill('  studio  ');
  await tags.press(',');
  await expect(tags).toHaveValue('');
  await expect(tags).toBeFocused();
  await tags.fill('    ');
  await tags.press('Enter');
  await expect(tags).toHaveValue('');
  await expect(device.getByRole('button', { name: /^Remove tag / })).toHaveCount(3);
  await expect(device.getByRole('button', { name: 'Remove tag studio' })).toBeInViewport({ ratio: 1 });
  await capture(page, 'tags-retained');
  const name = device.getByRole('textbox', { name: 'Name', exact: true });
  await reveal(name);
  const stored = await name.inputValue();
  await name.fill('   ');
  await name.press('Enter');
  await expect(name).toHaveAccessibleDescription('Enter a name.');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(device.getByText('Not saved', { exact: true })).toBeInViewport({ ratio: 1 });
  await capture(page, 'empty-name');
  await name.fill(stored);
  await name.press('Tab');
  await expect(device.getByRole('textbox', { name: 'Address', exact: true })).toBeFocused();
  await expect(name).not.toHaveAttribute('aria-invalid', 'true');
  await expect(device.getByText('Not saved')).toHaveCount(0);
}

for (const width of [320, 390]) {
  test.describe('Phone device draft at ' + String(width), () => {
    test.use({ viewport: { width, height: width === 320 ? 740 : 844 }, userAgent: width === 320 ? ANDROID : IPHONE });

    test('DEV-012: ignore duplicate tags, recover the name and inspect disabled SSH without saving', async ({ page, hub, watch }) => {
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
      await page.goto('/devices/' + DEVICE_IDS.macMini + '?tab=settings');
      await expect(page.getByRole('tab', { name: 'Settings', selected: true })).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(async () => { await document.fonts.ready; });
      await preserveTags(page);
      const ssh = page.locator('[data-connection="ssh"]');
      const advanced = ssh.getByRole('button', { name: 'Advanced settings' });
      // Monitoring and Power resolve above SSH. Wait for both rows and a stable target before centering.
      await expect(page.getByText('Reading daemon state.', { exact: true })).toHaveCount(0);
      await expect(page.getByText('Install or update the Anima daemon on this device to use this.', { exact: true })).toBeVisible();
      await advanced.scrollIntoViewIfNeeded();
      await reveal(advanced);
      await advanced.tap();
      await expect(advanced).toHaveCount(0);
      const port = ssh.getByLabel('Port', { exact: true });
      await expect(port).toHaveValue('22');
      await reveal(port);
      await port.press('Tab');
      const user = ssh.getByLabel('User name', { exact: true });
      await expect(user).toBeFocused();
      await expect(user).toBeInViewport({ ratio: 1 });
      await expect(user).toHaveCSS('outline-style', 'solid');
      await expect(ssh.getByRole('button', { name: /Remote Login settings|Test connection/ })).toHaveCount(0);
      await capture(page, 'advanced-disabled');
      for (const operation of ['UpdateDevice', 'UpdateDeviceOnOlderHub', 'TestConnection', 'SetCredential']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
