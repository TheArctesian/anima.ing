import type { Locator, Page } from '@playwright/test';
import { ANDROID, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { onOperations } from '../../gallery/steps';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test as base } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

const id = DEVICE_IDS.macMini;
const refused = { data: null, errors: [{ message: 'Could not save this change.', extensions: { code: 'INTERNAL' } }] };

interface Transfer { upload: boolean; download: boolean; copy: boolean; paste: boolean }

// Each synthetic hub owns its flags. A reload must read the last accepted write from that hub.
const test = base.extend<{ transfer: Transfer }>({
  transfer: async ({ context }, use) => {
    void context;
    await use({ upload: true, download: true, copy: true, paste: false });
  },
});

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context, transfer }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id !== id ? device : {
          ...device, transfer,
          ssh: { enabled: false, port: 22, username: '', auth: 'PASSWORD', credentialStored: false },
          rdp: { enabled: false, port: 3389, security: 'NLA', resizeMethod: 'DISPLAY_UPDATE' },
        }),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function reveal(control: Locator) {
  await expect(control).toBeVisible();
  await control.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const hit = (x: number, y: number) =>
      node.contains(document.elementFromPoint(box.left + box.width * x, box.top + box.height * y));
    // The switch has transparent corners. Sample the inset arcs and all four axis extremes.
    if (node.matches('[role="switch"]')) {
      return [0.1, 0.9].every(x => hit(x, 0.25) && hit(x, 0.5) && hit(x, 0.75))
        && hit(0.5, 0.1) && hit(0.5, 0.5) && hit(0.5, 0.9);
    }
    return [0.1, 0.9].every(x => [0.1, 0.9].every(y => hit(x, y)));
  })).toBe(true);
}

async function press(control: Locator, phone: boolean) {
  await reveal(control);
  if (phone) await control.tap();
  else await control.press('Enter');
}

async function capture(target: Locator, name: string) {
  await reveal(target);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function open(page: Page, phone: boolean, section: string) {
  await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'dark' : 'light');
  await page.goto('/devices/' + id + '?tab=settings&section=' + section);
  await expect(page.getByRole('tab', { name: 'Settings', selected: true })).toBeVisible();
  await page.evaluate(async () => { await document.fonts.ready; });
  if (phone) await expectPhoneFrame(page);
}

async function identity(page: Page, phone: boolean) {
  const device = page.locator('[data-section="device-settings-device"]');
  const name = device.getByRole('textbox', { name: 'Name', exact: true });
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('mac-mini');
  await name.fill('  ');
  await name.press('Enter');
  await expect(name).toHaveAccessibleDescription('Enter a name.');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await capture(name, 'required-name');
  await name.fill('mac-mini');
  await name.press('Tab');
  await expect(device.getByRole('textbox', { name: 'Address', exact: true })).toBeFocused();
  await expect(name).not.toHaveAttribute('aria-invalid', 'true');

  const tags = device.getByPlaceholder('Add tag');
  const remove = device.getByRole('button', { name: 'Remove tag lab', exact: true });
  await reveal(tags);
  if (phone) await tags.tap();
  await tags.fill(' lab ');
  await tags.press(',');
  await expect(tags).toHaveValue('');
  await expect(device.getByRole('status').filter({ hasText: 'Added tag lab' })).toHaveCount(1);
  await expect(device.getByText('Not saved', { exact: true })).toBeVisible();
  await expect(device.getByRole('alert')).toHaveText(/\S/);
  await tags.fill('lab');
  await tags.press('Enter');
  await expect(remove).toHaveCount(1);
  await capture(remove, 'refused-tag');
  await press(remove, phone);
  await expect(device.getByRole('status').filter({ hasText: 'Removed tag lab' })).toHaveCount(1);
  await expect(remove).toHaveCount(0);
  await expect(device.getByText('Not saved', { exact: true })).toHaveCount(0);
  await expect(device.getByRole('button', { name: 'Remove tag mac', exact: true })).toBeVisible();
}

async function policy(page: Page, phone: boolean, sent: unknown[]) {
  const sessions = page.getByRole('region', { name: 'Sessions and files' });
  const limit = sessions.getByRole('textbox', { name: 'Session limit' });
  const retry = sessions.getByRole('button', { name: 'Retry' });
  await expect(limit).toBeDisabled();
  await expect(sessions.getByRole('alert')).toContainText('Sessions did not load.');
  await capture(retry, 'policy-offline');
  await press(retry, phone);
  await expect(limit).toHaveValue('2');
  await expect(limit).toBeEnabled();
  await expect(retry).toHaveCount(0);
  await limit.fill('101');
  await limit.press('Enter');
  await expect(limit).toHaveAttribute('aria-invalid', 'true');
  await expect(limit).toHaveAccessibleDescription(/Use a whole number from 1 to 100/);
  await capture(limit, 'policy-invalid');
  const step = sessions.getByRole('button', { name: 'One more' });
  const edges = (control: Locator) => control.evaluate(node => {
    const { top, bottom } = node.getBoundingClientRect();
    return { top, bottom };
  });
  expect(await edges(limit)).toEqual(await edges(step));
  expect(sent).toEqual([]);
  await limit.fill('2');
  await limit.press('Enter');
  await expect(limit).not.toHaveAttribute('aria-invalid', 'true');
  await press(step, phone);
  await expect(limit).toHaveValue('3');
  await expect(sessions.getByRole('status').filter({ hasText: 'Saved' })).toHaveCount(1);
  expect(sent).toEqual([{ id, input: { sessionLimit: 3 } }]);
  for (const name of ['Upload', 'Download', 'Copy from it', 'Paste to it']) {
    await expect(sessions.getByRole('switch', { name, exact: true })).toBeEnabled();
  }
  await capture(limit, 'policy-saved');
}

async function sshSetup(page: Page, phone: boolean) {
  const ssh = page.locator('[data-connection="ssh"]');
  const disclosure = ssh.getByRole('button', { name: /^SSH/, expanded: true });
  await expect(disclosure).toBeFocused();
  await press(ssh.getByRole('button', { name: 'Enable SSH' }), phone);
  const alert = ssh.getByRole('alert');
  await expect(alert).toHaveText('Enter the user name you use to sign in to this computer.');
  await expect(ssh.getByLabel('User name', { exact: true })).toHaveValue('');
  await capture(alert, 'ssh-missing-user');
  await press(ssh.getByRole('button', { name: 'Advanced settings' }), phone);
  await expect(ssh.getByLabel('Port', { exact: true })).toHaveValue('22');
  await expect(ssh.getByRole('button', { name: 'Enable SSH' })).toHaveCount(0);
  await expect(ssh.getByText('None accepted yet. Test the connection to see it.')).toBeVisible();
  await expect(ssh.getByRole('button', { name: 'Remote Login settings' })).toHaveCount(0);
  await capture(ssh.getByLabel('User name', { exact: true }), 'ssh-advanced');
  await press(disclosure, phone);
  await expect(ssh.getByLabel('Port', { exact: true })).toHaveCount(0);
}

async function remote(page: Page, phone: boolean) {
  const vnc = page.locator('[data-connection="vnc"]');
  await press(vnc.getByRole('button', { name: /^VNC/, expanded: false }), phone);
  const port = vnc.getByLabel('Port', { exact: true });
  await expect(port).toHaveValue('5900');
  await expect(vnc.getByRole('note')).toContainText('VNC is not encrypted');
  await port.fill('65536');
  await port.press('Enter');
  await expect(port).toHaveAccessibleDescription('Enter a port from 1 to 65535.');
  await capture(port, 'vnc-invalid');
  await port.fill('5900');
  await port.press('Enter');
  await expect(port).not.toHaveAttribute('aria-invalid', 'true');
  await press(vnc.getByRole('button', { name: 'Screen Sharing setup' }), phone);
  const dialog = page.getByRole('dialog', { name: 'Set up macOS Screen Sharing' });
  await expect(dialog.getByRole('listitem')).toHaveCount(4);
  await expect(dialog.getByRole('button', { name: 'Open Sharing on this Mac' })).toHaveCount(0);
  await capture(dialog.getByRole('listitem').filter({ hasText: 'System Settings → General → Sharing' }), 'sharing-help');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await press(vnc.getByRole('button', { name: 'Test connection' }), phone);
  const result = vnc.getByText('The device did not answer.', { exact: true });
  await capture(result, 'vnc-unreachable');
  await port.fill('5901');
  await expect(result).toHaveCount(0);
  await port.fill('5900');
  await port.press('Enter');
}

async function rdpSettings(page: Page, phone: boolean) {
  const rdp = page.locator('[data-connection="rdp"]');
  await press(rdp.getByRole('button', { name: /Remote Desktop/, expanded: false }), phone);
  const security = rdp.getByLabel('Security', { exact: true });
  await expect(security).toHaveValue('NLA');
  await expect(rdp.getByLabel('On window resize')).toHaveValue('DISPLAY_UPDATE');
  await expect(rdp.getByRole('switch', { name: 'Ignore server certificate' })).not.toBeChecked();
  // Inspect the warning, reverting the draft before blur so no weak choice is ever submitted.
  await security.selectOption('RDP');
  const warning = rdp.getByText('Standard RDP security is weak: the sign-in is poorly protected.');
  await capture(warning, 'rdp-warning');
  await security.selectOption('NLA');
  await expect(warning).toHaveCount(0);
  await security.press('Tab');
  await expect(security).toHaveValue('NLA');
}

async function transfers(page: Page, phone: boolean, transfer: Transfer) {
  const answer = page.waitForResponse(response => /query\s+Device\s*\(/.test(response.request().postData() ?? ''));
  await open(page, phone, 'general');
  const { data: { device } } = await (await answer).json() as { data: { device: { id: string; transfer: Transfer } } };
  expect(device.id).toBe(id);
  const writes: unknown[] = [];
  await onOperations(page, ['UpdateDevice'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { input: { transfer: Transfer } } };
    writes.push(variables);
    if (writes.length === 1) return route.fulfill({ json: refused });
    Object.assign(transfer, variables.input.transfer);
    await route.fulfill({ json: { data: { updateDevice: { ...device, transfer } } } });
  });

  const sessions = page.getByRole('region', { name: 'Sessions and files' });
  const flags = { upload: 'Upload', download: 'Download', copy: 'Copy from it', paste: 'Paste to it' };
  const toggle = (flag: keyof Transfer) => sessions.getByRole('switch', { name: flags[flag], exact: true });
  const mark = (flag: keyof Transfer) => sessions.locator('.row')
    .filter({ has: page.getByRole('switch', { name: flags[flag], exact: true }) }).getByRole('status');
  const expected = { upload: true, download: true, copy: true, paste: false };
  async function verify() {
    for (const flag of ['upload', 'download', 'copy', 'paste'] as const) {
      await expect(toggle(flag)).toHaveAttribute('aria-checked', String(expected[flag]));
    }
  }
  await verify();
  await press(toggle('upload'), phone);
  await expect(toggle('upload')).toHaveAttribute('aria-checked', 'false');
  await expect(mark('upload')).toHaveText('Not saved');
  await capture(mark('upload'), 'files-refused');
  const requests = [{ id, input: { transfer: { ...expected, upload: false } } }];
  expect(writes).toEqual(requests);
  await page.reload();
  await verify();
  await expect(sessions.getByText('Not saved', { exact: true })).toHaveCount(0);

  for (const flag of ['upload', 'copy', 'download', 'paste'] as const) {
    await press(toggle(flag), phone);
    expected[flag] = !expected[flag];
    requests.push({ id, input: { transfer: { ...expected } } });
    await expect.poll(() => writes).toEqual(requests);
    await expect(mark(flag)).toHaveText('Saved');
    await verify();
  }
  await page.reload();
  await verify();
  await capture(toggle('paste'), 'transfer-reloaded');
  expect(writes).toEqual(requests);
  if (phone) await expectPhoneFrame(page);
}

for (const width of [320, 1280]) {
  const phone = width === 320;
  test.describe('Device settings at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: phone ? 740 : 900 }, hasTouch: phone, ...(phone ? { userAgent: ANDROID } : {}) });
    test.afterEach(async ({ hub, watch }) => {
      for (const operation of ['StartSession', 'TestConnection', 'AcceptServerCertificate', 'UpdateDeviceOnOlderHub', 'UpdateDevice', 'DeleteDevice']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('DEV-022 RA-036: recover rejected tag and limit drafts without mixing the writes', async ({ page }) => {
      const changes: unknown[] = [];
      const limits: unknown[] = [];
      let loads = 0;
      await onOperations(page, ['UpdateDevice'], async route => {
        changes.push((route.request().postDataJSON() as { variables: unknown }).variables);
        await route.fulfill({ json: refused });
      });
      await onOperations(page, ['DevicePolicy'], route =>
        route.fulfill({ json: ++loads === 1 ? refused : { data: { device: { sessionLimit: 2 } } } }));
      await onOperations(page, ['SetDevicePolicy'], async route => {
        limits.push((route.request().postDataJSON() as { variables: unknown }).variables);
        await route.fulfill({ json: { data: { updateDevice: { sessionLimit: 3 } } } });
      });
      await open(page, phone, 'general');
      await identity(page, phone);
      await policy(page, phone, limits);
      expect(loads).toBe(2);
      expect(changes).toEqual([{ id, input: { tags: ['mac', 'wake-relay', 'lab'] } }]);
    });

    test('RA-033 D17: discard a refused Files edit and persist each Files and Clipboard direction across reload', async ({ page, hub, transfer }) => {
      await transfers(page, phone, transfer);
      expect(hub.recording.where({ operation: 'SetDevicePolicy' })).toHaveLength(0);
    });

    test('DEV-013 RA-020: recover SSH setup, test saved VNC and inspect RDP warnings without connecting', async ({ page }) => {
      const probes: unknown[] = [];
      await onOperations(page, ['TestRemoteConnection'], async route => {
        probes.push((route.request().postDataJSON() as { variables: unknown }).variables);
        const testConnection = { reachable: false, authenticated: false, message: '', serverCertificate: null, certificateChanged: false };
        await route.fulfill({ json: { data: { testConnection } } });
      });
      await open(page, phone, 'ssh');
      await sshSetup(page, phone);
      await remote(page, phone);
      await rdpSettings(page, phone);
      expect(probes).toEqual([{ input: { deviceId: id, protocol: 'VNC' } }]);
    });
  });
}
