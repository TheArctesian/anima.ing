import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

const id = DEVICE_IDS.gpuBox;
const warnings = {
  vnc: ['VNC is not encrypted. Use it only over the VPN; prefer RDP or SSH.'],
  rdp: ['Ignoring the certificate means an impostor would not be detected.', 'Standard RDP security is weak: the sign-in is poorly protected.'],
};

function certificate(protocol: 'rdp' | 'vnc') {
  return {
    fingerprintSha256: Array.from({ length: 32 }, (_, i) => (protocol === 'vnc' ? 32 + i : 96 + i).toString(16)).join(':'),
    subject: 'CN=' + protocol + '-synthetic-workstation-' + 'example'.repeat(5) + '.lab.example.invalid',
    notAfter: '2031-07-08T12:00:00Z', firstSeenAt: '2026-12-04T15:00:00Z',
  };
}

test.use({ reducedMotion: 'reduce' });

function connections(sparse = false) {
  test.use({ hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id !== id ? device : {
          ...device, accessWarnings: ['UNENCRYPTED_VNC'],
          vnc: { enabled: true, port: 5900, username: null, credentialStored: false, credentialSource: null, serverCertificate: sparse ? { ...certificate('vnc'), subject: null, notAfter: null } : certificate('vnc') },
          rdp: {
            enabled: true, port: 3389, username: 'fixture', domain: null, security: 'RDP', ignoreCertificate: true, resizeMethod: 'DISPLAY_UPDATE',
            audioOut: false, microphone: false, sharedDrive: false, credentialStored: false, serverCertificate: sparse ? { ...certificate('rdp'), subject: null } : certificate('rdp'),
          },
        }),
      }),
    });
    await hub.signIn();
    await use(hub);
  } });
}

connections();

async function checkDetails(row: Locator) {
  const issues = await row.evaluate(root => {
    const bounds = root.getBoundingClientRect();
    const problems = [];
    for (const item of root.querySelectorAll('dl, dt, dd, [role="note"]')) {
      const rect = item.getBoundingClientRect();
      const name = item.tagName + ' ' + (item.textContent ?? '').slice(0, 20);
      // A typeface can paint outside the line box when vertical overflow is visible.
      const cutOff = getComputedStyle(item).overflowY !== 'visible' && item.scrollHeight > item.clientHeight + 1;
      if (rect.left < Math.max(bounds.left, 0) - 1 || rect.right > Math.min(bounds.right, innerWidth) + 1
        || item.scrollWidth > item.clientWidth + 1 || cutOff) {
        problems.push([name, 'clipped', item.clientWidth, item.scrollWidth, rect.right]);
      }
      // A value should have room for at least half the available row, even beside a long label.
      if (item.tagName === 'DD' && rect.width < bounds.width / 2) problems.push([name, 'crushed', rect.width, bounds.width]);
    }
    return problems;
  });
  expect.soft(issues).toEqual([]);
}

for (const [width, size] of [[320, 200], [1280, 100]] as const) {
  test.describe('DS-07: saved connection warnings at ' + String(width) + 'px and ' + String(size) + '%', () => {
    test.use({ viewport: { width, height: 800 }, hasTouch: width === 320 });
    for (const protocol of ['vnc', 'rdp'] as const) {
      test(protocol + ' keeps the warnings and full certificate readable', async ({ page, hub, watch }) => {
        await page.addInitScript(narrow => {
          localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
          if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        }, width === 320);
        await page.goto('/devices/' + id + '?tab=settings');
        const row = page.locator('[data-connection="' + protocol + '"]');
        const toggle = row.locator('button[aria-expanded]');
        await expect(toggle).toBeVisible();
        if (await toggle.getAttribute('aria-expanded') === 'false') await toggle.press('Enter');
        await expect(row.getByRole('note')).toHaveText(warnings[protocol]);
        const details = row.locator('dl[aria-label]');
        const saved = certificate(protocol);
        await expect(details.locator('dt')).toHaveText(['Fingerprint (SHA-256)', 'Subject', 'Valid until']);
        await expect(details.locator('dd')).toHaveText([saved.fingerprintSha256, saved.subject, '2031-07-08']);
        await page.evaluate(async scale => {
          document.documentElement.style.fontSize = String(scale) + '%';
          await document.fonts.ready;
        }, size);
        const capture = async (target: Locator, name: string) => {
          await target.evaluate(node => node.scrollIntoView({
            block: innerWidth <= 320 ? 'start' : 'center', inline: 'nearest',
          }));
          await page.screenshot({ path: test.info().outputPath(protocol + '-' + name + '.png'), animations: 'disabled', scale: 'css' });
        };
        if (width === 320) {
          await capture(row.getByRole('note').first(), 'warning');
          await capture(details.locator('dt').nth(1), 'subject');
        }
        await capture(details.locator('dt').first(), 'fingerprint');
        await checkDetails(row);
        for (const operation of ['UpdateDevice', 'TestRemoteConnection', 'TestConnection', 'AcceptServerCertificate', 'AcceptVncServerCertificate']) {
          expect(hub.recording.where({ operation })).toHaveLength(0);
        }
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}

test.describe('DS-07: connection feedback on a short phone', () => {
  connections(true);
  test.use({ viewport: { width: 320, height: 540 }, hasTouch: true });

  test('missing certificate details omit only the unavailable fields', async ({ page, hub, watch }) => {
    await page.goto('/devices/' + id + '?tab=settings');
    for (const protocol of ['vnc', 'rdp'] as const) {
      const row = page.locator('[data-connection="' + protocol + '"]');
      const toggle = row.locator('button[aria-expanded]');
      await expect(toggle).toBeVisible();
      if (await toggle.getAttribute('aria-expanded') === 'false') await toggle.tap();
      const details = row.locator('dl[aria-label]');
      const dates = protocol === 'rdp';
      await expect(details.locator('dt')).toHaveText(['Fingerprint (SHA-256)', ...(dates ? ['Valid until'] : [])]);
      await expect(details.locator('dd')).toHaveText([certificate(protocol).fingerprintSha256, ...(dates ? ['2031-07-08'] : [])]);
      await expect(row.getByRole('note')).toHaveText(warnings[protocol]);
      await checkDetails(row);
    }
    expect(hub.recording.where({ operation: 'UpdateDevice' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });

  test('refused password stays editable until Cancel and leaves no stale warning', async ({ page, watch }) => {
    await refusedPassword(page);
    expect(watch.pageErrors).toEqual([]);
  });

  test('refused text, menu and switch changes fit at double text and can be reverted', async ({ page, watch }) => {
    const reason = 'The database is unreachable.';
    let attempts = 0;
    await onOperations(page, ['UpdateDevice'], async route => {
      attempts++;
      await route.fulfill({ json: { data: null, errors: [{ message: reason, extensions: { code: 'UNAVAILABLE' } }] } });
    });
    await page.addInitScript(() => { localStorage.setItem('anima.typeface.ui', 'opendyslexic'); });
    await page.goto('/devices/' + id + '?tab=settings');
    const row = page.locator('[data-connection="rdp"]');
    const toggle = row.locator('button[aria-expanded]');
    await expect(toggle).toBeVisible();
    if (await toggle.getAttribute('aria-expanded') === 'false') await toggle.tap();
    const mark = row.getByRole('status').filter({ hasText: 'Not saved' });
    await revertName(page, row, mark, reason);
    expect(attempts).toBe(1);

    await revertOptions(page, row, mark);
    expect(attempts).toBe(3);
    expect(watch.pageErrors).toEqual([]);
  });
});

async function fitsFeedback(row: Locator, mark: Locator) {
  const box = await row.boundingBox();
  if (!box) throw new Error('Missing connection row');
  expect.soft(await row.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  expect.soft(await mark.evaluate(node => node.getBoundingClientRect().right)).toBeLessThanOrEqual(box.x + box.width + 1);
}

async function revertOptions(page: Page, row: Locator, mark: Locator) {
  const method = row.getByLabel('On window resize', { exact: true });
  await method.focus();
  await method.selectOption('RECONNECT');
  await method.press('Enter');
  await expect(mark).toBeVisible();
  await fitsFeedback(row, mark);
  await method.selectOption('DISPLAY_UPDATE');
  await method.press('Enter');
  await expect(mark).toHaveCount(0);

  const sound = row.getByRole('switch', { name: 'Play device sound' });
  await sound.press('Space');
  await expect(mark).toBeVisible();
  await fitsFeedback(row, mark);
  await expect(sound).toBeChecked();
  await mark.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath('switch.png'), animations: 'disabled', scale: 'css' });
  const microphone = row.getByText('Send microphone', { exact: true });
  expect(await microphone.evaluate(label => {
    const text = label.firstChild;
    if (!text) throw new Error('Missing microphone label');
    const word = document.createRange();
    word.setStart(text, 'Send '.length);
    word.setEnd(text, 'Send microphone'.length);
    return word.getClientRects().length;
  })).toBe(1);
  await sound.press('Space');
  await expect(mark).toHaveCount(0);
  await expect(sound).not.toBeChecked();
}

async function revertName(page: Page, row: Locator, mark: Locator, reason: string) {
  const field = row.locator('#device-rdp-username');
  await expect(field).toHaveValue('fixture');
  await page.evaluate(async () => { document.documentElement.style.fontSize = '200%'; await document.fonts.ready; });
  await field.fill('unsaved');
  await field.press('Enter');
  await expect(field).toHaveAccessibleDescription(reason);
  await expect(field).toHaveAttribute('aria-invalid', 'true');
  await expect(field).toBeFocused();
  await expect(field).toHaveValue('unsaved');
  await expect(mark).toBeVisible();
  await mark.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath('refused.png'), animations: 'disabled', scale: 'css' });
  await fitsFeedback(row, mark);
  const problem = row.getByText(reason, { exact: true });
  await expect(problem).toBeVisible();
  expect.soft(await problem.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await field.fill('fixture');
  await field.press('Enter');
  await expect(field).not.toHaveAttribute('aria-invalid', 'true');
  await expect(mark).toHaveCount(0);
  await expect(row.getByText(reason)).toHaveCount(0);
}

async function refusedPassword(page: Page) {
  const reason = 'The hub did not store the password.';
  let attempts = 0;
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['SetRdpCredential'], async route => {
    attempts++;
    await gate;
    await route.fulfill({ json: { data: null, errors: [{ message: 'The database is unreachable.', extensions: { code: 'UNAVAILABLE' } }] } });
  });
  await page.addInitScript(() => { localStorage.setItem('anima.typeface.ui', 'opendyslexic'); });
  await page.goto('/devices/' + id + '?tab=settings');
  const row = page.locator('[data-connection="rdp"]');
  const toggle = row.locator('button[aria-expanded]');
  await expect(toggle).toBeVisible();
  if (await toggle.getAttribute('aria-expanded') === 'false') await toggle.tap();
  const add = row.getByRole('button', { name: 'Add password' });
  await add.tap();
  const field = row.locator('#device-rdp-password');
  const mark = row.getByRole('status').filter({ hasText: 'Not saved' });
  await page.evaluate(async () => { document.documentElement.style.fontSize = '200%'; await document.fonts.ready; });
  await field.fill('synthetic fixture');
  await field.press('Enter');
  try {
    await expect(field).not.toBeEditable();
    await expect(row.getByRole('button', { name: 'Cancel', exact: true })).toBeEnabled();
    await field.press('Enter');
  } finally {
    release();
  }
  await expect(mark).toBeVisible();
  await expect(field).toBeEditable();
  await expect(field).toBeFocused();
  await expect(field).toHaveValue('synthetic fixture');
  const alert = row.getByRole('alert').filter({ hasText: reason });
  await expect(alert).toHaveCount(1);
  await expect.poll(() => alert.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return [box.top + 1, box.bottom - 1].every(y => node.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
  await page.screenshot({ path: test.info().outputPath('secret.png'), animations: 'disabled', scale: 'css' });
  await fitsFeedback(row, mark);
  await expect(field).toHaveAccessibleDescription(reason);
  await row.getByRole('button', { name: 'Cancel', exact: true }).press('Enter');
  await expect(add).toBeFocused();
  await expect(mark).toHaveCount(0);
  await add.tap();
  await expect(field).toHaveValue('');
  await expect(field).toHaveAccessibleDescription('');
  expect(attempts).toBe(1);
}
