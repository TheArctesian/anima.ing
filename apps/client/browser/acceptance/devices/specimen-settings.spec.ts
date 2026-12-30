import type { Locator, Page, TestInfo } from '@playwright/test';
import { IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { expect, test } from '../../test-hub';

async function frame(page: Page, info: TestInfo, anchor: Locator, name: string): Promise<void> {
  await anchor.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(anchor).toBeInViewport();
  await page.screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function filterDevices(page: Page, info: TestInfo, phone: boolean): Promise<void> {
  const lane = page.locator('section[aria-labelledby="specimen-devices"]');
  const tally = lane.getByRole('group', { name: 'Show devices by status' });
  const degraded = tally.getByRole('button', { name: /degraded/i });
  const table = lane.locator('table');
  const cards = lane.getByRole('list', { name: 'Devices' });
  const garage = table.getByRole('link', { name: 'pi-garage', exact: true });
  await expect(garage).toBeVisible();
  if (phone) await degraded.tap();
  else await degraded.press('Enter');
  await expect(degraded).toHaveAttribute('aria-pressed', 'true');
  await expect(garage).toHaveCount(0);
  await expect(cards.getByRole('article')).toHaveCount(2);
  for (const name of ['pop-os', 'nas']) {
    const link = page.getByRole('link', { name, exact: true });
    await expect(table.getByRole('link', { name, exact: true })).toBeVisible();
    const card = cards.getByRole('article').filter({ has: link });
    await expect(card.getByText('Degraded', { exact: true })).toBeVisible();
  }
  await frame(page, info, table, 'degraded');
  if (phone) await degraded.tap();
  else await degraded.press('Space');
  await expect(degraded).toHaveAttribute('aria-pressed', 'false');
  await expect(garage).toBeVisible();
  await expect(cards.getByRole('article')).toHaveCount(6);
  await expect(cards.getByText('Down', { exact: true })).toBeVisible();
  await frame(page, info, cards.getByRole('article').first(), 'restored');
}

async function correctName(page: Page, info: TestInfo): Promise<void> {
  const lane = page.locator('section[aria-labelledby="specimen-device-settings"]');
  const name = lane.locator('#device-name');
  const error = lane.locator('#device-name-error');
  const mark = lane.locator('.row').filter({ has: page.locator('#device-name') }).getByRole('status');
  await expect(name).toHaveValue('pop-os');
  await name.fill('atlas');
  await name.press('Enter');
  await expect(error).toHaveText('Another device has this name.');
  await expect(error).toBeVisible();
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveValue('atlas');
  await expect(mark).toHaveText('Not saved');
  await frame(page, info, name, 'refused');
  await name.fill('demo-laptop');
  await name.press('Tab');
  await expect(mark).toHaveText('Saved');
  await expect(error).toHaveCount(0);
  await expect(name).not.toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveValue('demo-laptop');
  await frame(page, info, name, 'saved');
}

// The specimen's fake device and refusal policy exist only in an opted-in build.
if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const [width, theme] of [[390, 'light'], [1440, 'dark']] as const) {
    const phone = width === 390;
    test.describe('Device specimen at ' + width, () => {
      test.use({
        signedIn: true, reducedMotion: 'reduce', viewport: { width, height: 900 },
        hasTouch: phone, ...(phone ? { userAgent: IPHONE } : {}),
      });
      test('DS-07: filter rows and cards together and correct a refused name', async ({ page, watch, hub }, info) => {
        await page.emulateMedia({ colorScheme: theme });
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/specimen');
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await page.evaluate(() => document.fonts.ready);
        if (phone) await expectPhoneFrame(page);
        await filterDevices(page, info, phone);
        await correctName(page, info);
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });
    });
  }
}
