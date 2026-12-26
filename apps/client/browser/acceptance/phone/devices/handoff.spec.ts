import { encode } from 'uqr';
import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { standInShell } from '../../../design/shell';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';

const discarded = 'anima-invite.1.discarded.anima-link.1.test-address';
const replacement = 'anima-invite.1.replacement.anima-link.1.test-address';

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

async function scanner(page: Page) {
  const attempts: unknown[] = [];
  await page.exposeFunction('attemptJoin', (invite: unknown) => { attempts.push(invite); });
  await page.evaluate(() => {
    const bridge = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
    };
    const invoke = bridge.invoke;
    bridge.invoke = async (command, args) => {
      if (command !== 'link_join') return invoke(command, args);
      await Reflect.get(window, 'attemptJoin')(args?.invite);
      throw Object.assign(new Error('Synthetic expiration'), { code: 'no-answer' });
    };
    const getUserMedia = () => Promise.reject(new DOMException('No camera', 'NotAllowedError'));
    Object.defineProperty(navigator, 'mediaDevices', { value: { getUserMedia } });
  });
  return attempts;
}

async function scan(page: Page, code: string) {
  const png = await page.evaluate(rows => {
    const bitmap = document.createElement('canvas');
    bitmap.width = bitmap.height = rows.length * 8;
    const pen = bitmap.getContext('2d');
    if (!pen) throw new Error('Missing canvas context');
    pen.scale(8, 8);
    rows.forEach((row, y) => row.forEach((black, x) => {
      pen.fillStyle = black ? 'black' : 'white';
      pen.fillRect(x, y, 1, 1);
    }));
    return bitmap.toDataURL().slice('data:image/png;base64,'.length);
  }, encode(code, { border: 4 }).data);
  await page.getByRole('button', { name: 'Add device', exact: true }).tap();
  const dialog = page.getByRole('dialog', { name: 'Add device' });
  await dialog.getByRole('button', { name: 'Scan enrollment QR' }).tap();
  await expect(dialog.getByRole('status')).toContainText('Camera unavailable');
  const choosing = page.waitForEvent('filechooser');
  await dialog.getByRole('button', { name: 'Choose QR image' }).tap();
  await (await choosing).setFiles({ name: 'invite.png', mimeType: 'image/png', buffer: Buffer.from(png, 'base64') });
  await expect(page).toHaveURL(/\/welcome\/join$/);
  await expect(page.getByText('Joining replaces this device', { exact: false })).toBeVisible();
  await expect(page.getByLabel('Invite', { exact: true })).toHaveValue(code);
}

async function checkStorage(page: Page) {
  const persisted = await page.evaluate(() => JSON.stringify([location.href, history.state, sessionStorage, localStorage]));
  expect(persisted.includes('anima-invite.1.')).toBe(false);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light']] as const) {
  test(`DS-14: review a scanned invite once and discard canceled or expired codes at ${width}px in ${theme}`, async ({ page, hub, watch }) => {
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await page.addInitScript(standInShell, { origin: HUB_ORIGIN, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.goto('/devices');
    await expect(page.getByRole('button', { name: 'Add device', exact: true })).toBeVisible();
    const attempts = await scanner(page);
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await scan(page, discarded);
    const readable = await page.getByLabel('Invite', { exact: true }).evaluate(field => {
      const style = getComputedStyle(field);
      const width = field.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
      const height = field.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
      return { ems: width / parseFloat(style.fontSize), lines: height / parseFloat(style.lineHeight) };
    });
    expect(readable.ems).toBeGreaterThanOrEqual(5);
    expect(readable.lines).toBeGreaterThanOrEqual(1.98);
    await checkStorage(page);
    await page.screenshot({ path: test.info().outputPath('review.png'), scale: 'css' });
    await page.getByRole('link', { name: 'Back' }).tap();
    await expect(page).toHaveURL(/\/devices$/);
    await page.goBack();
    const field = page.getByLabel('Invite', { exact: true });
    await expect(field).toHaveValue('');
    await page.goForward();
    await scan(page, replacement);
    expect(attempts).toEqual([]);
    const join = page.getByRole('button', { name: 'Join hub' });
    await join.tap();
    await expect(page.getByRole('alert').filter({ hasText: 'used, expired or wrong' })).toBeVisible();
    await expect(field).toHaveValue('');
    await expect(field).toBeFocused();
    await checkStorage(page);
    await page.screenshot({ path: test.info().outputPath('expired.png'), scale: 'css' });
    await join.tap();
    await expect(page.getByText('Paste the invite from the hub.')).toBeVisible();
    expect(attempts).toEqual([replacement]);
    expect(hub.recording.where({ operation: 'CreateLinkInvite' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
