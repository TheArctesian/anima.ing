import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { storedSettings } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';
import { LAST, serveThreads } from './marked-threads';
import { installCodeAnswers } from './answers';

// The threads of other computers on a phone: settle and snooze from the row and in the thread, and earlier turns by scrolling. Runs with `GALLERY_CODE_PHONE=1`.

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-phone/threads/', import.meta.url));
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148';
test.skip(process.env['GALLERY_CODE_PHONE'] !== '1', 'The phone pictures of the Code page are made only when asked.');
test.use({ viewport: { width: 390, height: 844 }, userAgent: IPHONE, hasTouch: true, isMobile: false, colorScheme: 'dark' });
test.beforeAll(() => mkdirSync(FOLDER, { recursive: true }));

test.beforeEach(async ({ page }) => {
  await page.context().addInitScript((stored) => {
    for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  }, storedSettings({ theme: 'dark', width: 390, dyslexic: false, folder: '' }));
  await installDesktopShell(page.context(), EVERY_STATE);
  const hub = await installSyntheticHub(page.context(), {});
  await installCodeAnswers(page.context());
  await hub.signIn();
  await serveThreads(page);
});

const shot = (page: Page, name: string) => page.screenshot({ path: `${FOLDER}${name}.png` });

test('a thread settles and snoozes from its row', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/code`);
  const settle = page.getByRole('button', { name: 'Settle Tidy the order summary' });
  await expect(settle).toBeAttached();
  await shot(page, 'inbox');
  await settle.scrollIntoViewIfNeeded();
  await page.waitForTimeout(400);
  await shot(page, 'row-actions');
  const box = await settle.boundingBox();
  expect(Math.min(box?.width ?? 0, box?.height ?? 0)).toBeGreaterThanOrEqual(44);
  await settle.click();
  await expect(settle).toHaveCount(0);
  await page.getByRole('button', { name: 'Snooze Read the audit' }).click();
  await expect(page.getByRole('dialog', { name: 'Snooze' })).toBeVisible();
  await page.waitForTimeout(400);
  await shot(page, 'snooze');
  await page.getByRole('dialog', { name: 'Snooze' }).getByRole('button').filter({ hasText: /hour|Tomorrow/u }).first().click();
  await expect(page.getByRole('button', { name: 'Snooze Read the audit' })).toHaveCount(0);
  await shot(page, 'marked');
});

test('a thread opens at its end, loads earlier turns by scrolling and settles in place', async ({ page }) => {
  await page.goto(`${HUB_ORIGIN}/code?thread=grok-1`);
  await expect(page.getByText(`Answer ${String(LAST)}.`, { exact: false })).toBeInViewport();
  await page.waitForTimeout(400);
  await shot(page, 'conversation');
  await expect(page.getByText('Question 55', { exact: true })).toHaveCount(0);
  const anchor = await page.getByText('Question 57', { exact: true }).elementHandle();
  if (anchor === null) throw new Error('Missing first question');
  await anchor.evaluate((node) => { node.scrollIntoView({ block: 'center' }); });
  const oldTop = await anchor.evaluate((node) => node.getBoundingClientRect().top);
  await expect(page.getByText('Question 27', { exact: true })).toBeAttached();
  await page.waitForTimeout(300);
  expect(Math.abs(await anchor.evaluate((node) => node.getBoundingClientRect().top) - oldTop)).toBeLessThan(2);
  await expect(page.getByRole('button', { name: 'Jump to latest message', exact: true })).toBeVisible();
  await shot(page, 'earlier');
  await page.getByRole('button', { name: 'Settle Tidy the order summary' }).first().click();
  await expect(page.getByRole('button', { name: 'Un-settle Tidy the order summary' }).first()).toBeVisible();
  await page.locator('.conversation-heading summary').click();
  await page.waitForTimeout(400);
  await shot(page, 'details');
});
