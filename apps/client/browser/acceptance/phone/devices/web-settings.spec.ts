import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../../screens';

const suggestion = { checkId: '0190a000-0000-7000-8013-000000000093', label: 'Panel', url: 'https://panel.example' };
const dashboard = 'http://mac-mini.annex.example:3000/status';

test.use({
  hasTouch: true, reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id === DEVICE_IDS.macMini
          ? { ...device, webInterfaceSuggestions: [suggestion] } : device),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function reveal(control: Locator) {
  await expect(control).toBeVisible();
  await control.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await reachable(control);
}

async function reachable(control: Locator) {
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    return box.left >= 0 && box.right <= innerWidth && [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
      node.contains(document.elementFromPoint(box.left + box.width * x, box.top + box.height * y))));
  })).toBe(true);
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function recoverAddress(page: Page) {
  const device = page.locator('[data-section="device-settings-device"]');
  const address = device.getByRole('textbox', { name: 'Address', exact: true });
  await expect(address).toHaveValue(/.+/);
  const stored = await address.inputValue();
  const selected = page.getByRole('tab', { name: 'Settings', selected: true }).locator('.word');
  await reachable(selected);
  await reveal(address);
  await address.tap();
  await address.fill('https://panel.example');
  await address.press('Enter');
  await expect(address).toBeFocused();
  await expect(address).toHaveAttribute('aria-invalid', 'true');
  await expect(address).toHaveAccessibleDescription(/Enter a valid host name or IP address\./);
  await expect(device.getByText('Not saved', { exact: true })).toBeVisible();
  await reachable(device.getByText('Enter a valid host name or IP address.', { exact: true }));
  await capture(page, 'invalid-host');
  await address.fill(stored);
  await address.press('Tab');
  await expect(address).not.toBeFocused();
  await expect(address).not.toHaveAttribute('aria-invalid', 'true');
  await expect(device.getByText('Not saved', { exact: true })).toHaveCount(0);
  await expect(address).toHaveAccessibleDescription('Host name or IP address.');
  await expect(device.getByText('Enter a valid host name or IP address.')).toHaveCount(0);
}

async function dismissSuggestion(web: Locator) {
  const page = web.page();
  const sent: unknown[] = [];
  await onOperations(page, ['DismissWebInterfaceSuggestion'], async route => {
    const request = route.request().postDataJSON() as { variables: unknown };
    sent.push(request.variables);
    await route.fulfill({ json: { data: { dismissWebInterfaceSuggestion: suggestion.checkId } } });
  });
  const dismiss = web.getByRole('button', { name: 'Dismiss Panel' });
  // Let the device rows above Web interfaces settle before centering the suggestion.
  await expect(page.getByText('Reading daemon state.', { exact: true })).toHaveCount(0);
  await expect(page.getByText('Install or update the Anima daemon on this device to use this.', { exact: true })).toBeVisible();
  await dismiss.scrollIntoViewIfNeeded();
  await reveal(dismiss);
  await reachable(web.getByRole('button', { name: 'Add Panel' }));
  const url = web.getByText(suggestion.url, { exact: true });
  await reachable(url);
  expect(await url.evaluate(node => {
    const label = node.previousElementSibling?.getBoundingClientRect();
    const text = document.createRange();
    text.selectNodeContents(node);
    return label && label.bottom < node.getBoundingClientRect().top && text.getClientRects().length === 1;
  })).toBe(true);
  await capture(page, 'suggestion');
  await dismiss.tap();
  await expect(web.getByRole('heading', { name: 'Suggested from HTTP checks' })).toHaveCount(0);
  expect(sent).toEqual([{ checkId: suggestion.checkId }]);
  await expect(web.getByLabel('URL', { exact: true })).toHaveValue(dashboard);
}

async function rejectDraft(web: Locator) {
  const add = web.getByRole('button', { name: 'Add web interface' });
  await reveal(add);
  await add.tap();
  const draft = web.locator('form').filter({ has: web.page().getByRole('button', { name: 'Cancel' }) });
  const url = draft.getByLabel('URL', { exact: true });
  await draft.getByLabel('Label', { exact: true }).fill('Panel');
  await url.fill('ftp://panel.example');
  const destination = draft.getByLabel('Open in');
  await destination.selectOption('SYSTEM_BROWSER');
  await reveal(add);
  await add.tap();
  await expect(url).toHaveAttribute('aria-invalid', 'true');
  await expect(url).toHaveAccessibleDescription('Enter an http or https URL, such as https://pve.lan:8006.');
  await expect(destination).toHaveValue('SYSTEM_BROWSER');
  await expect(url).toHaveValue('ftp://panel.example');
  await reveal(url);
  await reachable(draft.getByText(/Enter an http or https URL/));
  await capture(web.page(), 'invalid-web');
  const cancel = draft.getByRole('button', { name: 'Cancel' });
  await reveal(cancel);
  await cancel.tap();
  await expect(draft).toHaveCount(0);
  await expect(web.getByLabel('URL', { exact: true })).toHaveValue(dashboard);
}

async function visibleRing(button: Locator) {
  await expect.poll(() => button.evaluate(node => {
    const style = getComputedStyle(node);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const rect = node.getBoundingClientRect();
    return style.outlineStyle === 'solid' && parseFloat(style.outlineWidth) >= 2 &&
      rect.left >= ring && rect.top >= ring && rect.bottom + ring <= innerHeight && rect.right + ring <= innerWidth;
  })).toBe(true);
}

async function keepDashboard(web: Locator) {
  const page = web.page();
  const remove = web.getByRole('button', { name: 'Delete', exact: true });
  await reveal(remove);
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await web.getByRole('button', { name: 'Save', exact: true }).press(tab);
  await expect(remove).toBeFocused();
  await visibleRing(remove);
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Delete Dashboard?' });
  await expect(dialog).toHaveAccessibleDescription('Anima.ing stops showing ' + dashboard + ' for this device.');
  const cancel = dialog.getByRole('button', { name: 'Cancel' });
  await expect(cancel).toBeFocused();
  await expect(dialog).toHaveCSS('opacity', '1');
  await expect(dialog.locator('.glass-layer')).toHaveAttribute('data-solid');
  await visibleRing(cancel);
  await reachable(cancel);
  await reachable(dialog.getByRole('button', { name: 'Delete Dashboard' }));
  await capture(page, 'confirm-removal');
  await cancel.press('Enter');
  await expect(dialog).toBeHidden();
  await expect(remove).toBeFocused();
  await visibleRing(remove);
  await reachable(remove);
  await expect(web.getByLabel('URL', { exact: true })).toHaveValue(dashboard);
  await expect(web.getByRole('button', { name: 'Save', exact: true })).toBeDisabled();
  await capture(page, 'kept');

  // Reopen with touch after a keyboard dismissal. Neither button should retain the forced ring.
  await remove.tap();
  await expect(cancel).toBeFocused();
  await expect(cancel).not.toHaveAttribute('data-confirm-keyboard');
  await cancel.tap();
  await expect(dialog).toBeHidden();
  await expect(remove).not.toHaveAttribute('data-confirm-keyboard');
  await expect(web.getByLabel('URL', { exact: true })).toHaveValue(dashboard);
}

for (const width of [320, 390]) {
  test.describe('Phone device settings at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: width === 320 ? 740 : 844 }, userAgent: width === 320 ? ANDROID : IPHONE });

    test('WEB-001: distinguish device addresses from web URLs and keep the saved dashboard', async ({ page, hub, watch }) => {
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
      await page.goto('/devices/' + DEVICE_IDS.macMini + '?tab=settings');
      const web = page.getByRole('region', { name: 'Web interfaces', exact: true });
      await expect(web).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(async () => { await document.fonts.ready; });
      await recoverAddress(page);
      await dismissSuggestion(web);
      await rejectDraft(web);
      await keepDashboard(web);
      for (const operation of ['UpdateDevice', 'UpdateDeviceOnOlderHub', 'CreateWebInterface', 'UpdateWebInterface',
        'AcceptWebInterfaceSuggestion', 'DeleteWebInterface', 'DeleteDevice']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
