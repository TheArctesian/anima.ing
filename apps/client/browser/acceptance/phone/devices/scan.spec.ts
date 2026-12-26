import { encode } from 'uqr';
import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { standInShell } from '../../../design/shell';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';

async function checkActions(dialog: Locator) {
  const clipped = await dialog.evaluate(surface => Array.from(surface.querySelectorAll('button')).filter(button => {
    const box = button.getBoundingClientRect();
    return box.height < 44 || box.width < 44 || button.scrollWidth > button.clientWidth + 1 ||
      button.scrollHeight > button.clientHeight + 1 || box.left < 0 || box.right > innerWidth;
  }).map(button => button.textContent));
  expect(clipped).toEqual([]);
}

// Generate a blank bitmap or a QR for an unrelated purpose. The scanner sees no personal images.
async function picture(page: Page, blank: boolean) {
  const rows = encode('https://example.invalid/not-an-invite', { border: 4 }).data;
  const png = await page.evaluate(({ matrix, blank }) => {
    const canvas = document.createElement('canvas');
    const size = blank ? 1200 : matrix.length * 6;
    canvas.width = canvas.height = size;
    const context = canvas.getContext('2d');
    if (!context) throw new Error('Missing image context');
    context.fillStyle = 'white';
    context.fillRect(0, 0, size, size);
    context.fillStyle = 'black';
    if (!blank) matrix.forEach((row, y) => row.forEach((dark, x) => {
      if (dark) context.fillRect(x * 6, y * 6, 6, 6);
    }));
    return canvas.toDataURL().slice('data:image/png;base64,'.length);
  }, { matrix: rows, blank });
  return Buffer.from(png, 'base64');
}

async function selectImage(page: Page, choose: Locator, buffer: Buffer, keyboard = false) {
  if (keyboard) {
    await choose.focus();
    await expect(choose).toBeFocused();
  }
  const [file] = await Promise.all([
    page.waitForEvent('filechooser'),
    keyboard ? page.keyboard.press('Enter') : choose.tap(),
  ]);
  await file.setFiles({ name: 'sample.png', mimeType: 'image/png', buffer });
}

async function mockCamera(page: Page, mode: 'denied' | 'deferred') {
  await page.evaluate(choice => {
    function getUserMedia() {
      sessionStorage.setItem('camera-request', choice);
      if (choice === 'denied') return Promise.reject(new DOMException('Synthetic denial', 'NotAllowedError'));
      return new Promise(resolve => {
        const track = { stop: () => sessionStorage.setItem('camera-stopped', 'yes') };
        window.addEventListener('camera-ready', () => resolve({ getTracks: () => [track] }), { once: true });
      });
    }
    Object.defineProperty(navigator, 'mediaDevices', { value: { getUserMedia } });
  }, mode);
}

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

for (const width of [320, 390]) {
  for (const theme of ['light', 'dark']) {
    test(`DS-14: recover from a denied enrollment camera at ${width}px in ${theme}`, async ({ page, hub, watch }) => {
      await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
      await page.addInitScript(standInShell, { origin: HUB_ORIGIN, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      await page.goto('/devices');
      const search = page.getByRole('searchbox', { name: 'Search by name' });
      await search.fill('mac-mini');
      await expect(page).toHaveURL(url => url.searchParams.get('q') === 'mac-mini');
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      const add = page.getByRole('button', { name: 'Add device', exact: true });
      await add.focus();
      await add.tap();
      const dialog = page.getByRole('dialog', { name: 'Add device' });
      const scan = dialog.getByRole('button', { name: 'Scan enrollment QR' });
      await expect(scan).toBeVisible({ timeout: 4000 });
      await page.screenshot({ path: test.info().outputPath('add.png'), scale: 'css', animations: 'disabled' });
      await checkActions(dialog);
      // Keep chooser interception active across all three selections, including keyboard retry.
      let selections = 0;
      page.on('filechooser', () => { selections++; });
      await mockCamera(page, 'denied');
      await scan.tap();
      expect(await page.evaluate(() => sessionStorage.getItem('camera-request'))).toBe('denied');
      const note = dialog.getByRole('status');
      await expect(note).toContainText('Camera unavailable');
      await page.screenshot({ path: test.info().outputPath('denied.png'), scale: 'css', animations: 'disabled' });
      await checkActions(dialog);
      const choose = dialog.getByRole('button', { name: 'Choose QR image' });
      await selectImage(page, choose, Buffer.from('invalid'));
      await expect(note).toContainText('That image could not be read');
      await selectImage(page, choose, await picture(page, true), true);
      await expect(note).toContainText('No QR code was found');
      await selectImage(page, choose, await picture(page, false));
      await expect(note).toContainText('That QR code is for a different purpose');
      expect(selections).toBe(3);
      await expect(note).toBeInViewport({ ratio: 0.99 });
      await page.screenshot({ path: test.info().outputPath('wrong-code.png'), scale: 'css', animations: 'disabled' });
      await dialog.getByRole('button', { name: 'Close scanner' }).tap();
      await expect(scan).toBeFocused();
      await page.keyboard.press('Escape');
      await expect(dialog).toHaveCount(0);
      await expect(add).toBeFocused();
      await expect(search).toHaveValue('mac-mini');
      await expect(page.getByRole('button', { name: 'VNC to mac-mini' })).toBeVisible();
      await expect(page).toHaveURL(url => url.searchParams.get('q') === 'mac-mini');
      expect(hub.recording.where({ operation: 'CreateLinkInvite' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  }
}

test('DS-14: closing the scanner releases a camera that arrives after dismissal', async ({ page, watch }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.addInitScript(standInShell, { origin: HUB_ORIGIN, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
  await page.goto('/devices');
  await page.getByRole('button', { name: 'Add device', exact: true }).tap();
  const scan = page.getByRole('button', { name: 'Scan enrollment QR' });
  await mockCamera(page, 'deferred');
  await scan.tap();
  expect(await page.evaluate(() => sessionStorage.getItem('camera-request'))).toBe('deferred');
  await page.getByRole('button', { name: 'Close scanner' }).tap();
  await expect(scan).toBeFocused();
  await page.evaluate(() => window.dispatchEvent(new Event('camera-ready')));
  await expect.poll(() => page.evaluate(() => sessionStorage.getItem('camera-stopped'))).toBe('yes');
  await expect(page.locator('video[aria-label="QR camera preview"]')).toHaveCount(0);
  await expect(scan).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});
