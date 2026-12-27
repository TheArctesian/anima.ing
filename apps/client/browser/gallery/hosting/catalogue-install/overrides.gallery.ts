import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { ADMISSION_TIME, ENTRY, MACHINE, OPERATION, overrideFixture } from './overrides.fixture';
import { breakpoint } from '../../../../src/lib/motion/tokens';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h75/', import.meta.url));
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1600, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function verifyRecheck(page: Page, mode: Mode, operations: readonly string[]): Promise<void> {
  if (mode.folder === 'desktop-light') {
    await page.getByLabel('Authenticator code').fill('777777');
    await page.clock.setFixedTime(ADMISSION_TIME + 5_000);
    await page.getByRole('button', { name: 'Check machine' }).click();
    await expect(page.getByLabel('Authenticator code')).toHaveValue('');
    await page.getByLabel('Authenticator code').fill('666666');
    await page.getByRole('button', { name: 'Refresh status' }).click();
    await expect(page.getByLabel('Authenticator code')).toHaveValue('');
  }
  if (mode.folder === 'phone-dark') {
    await page.getByLabel('Authenticator code').fill('888888');
    await page.clock.setFixedTime(ADMISSION_TIME + 45_000);
    await expect(page.getByText('Check expired', { exact: true })).toBeVisible();
    await expect(page.getByLabel('Authenticator code')).toBeHidden();
    await expect(page.getByRole('button', { name: 'Approve and queue apply' })).toBeHidden();
    await expect(page.getByRole('button', { name: 'Check machine' })).toBeVisible();
    expect(operations).toEqual(['preview', 'prepare', 'check']);
    await page.screenshot({ path: `${FOLDER}${mode.folder}-expired.png` });
    await page.getByRole('button', { name: 'Check machine' }).click();
    await expect(page.getByLabel('Authenticator code')).toHaveValue('');
  }
}

for (const mode of MODES) {
  test(`H75 reviews typed Catalogue settings at ${mode.width} px in ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.clock.setFixedTime(ADMISSION_TIME);
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    const operations = await overrideFixture(page);
    await page.goto(`${HUB_ORIGIN}/hosting/catalogue/settings/${ENTRY}`);
    await expect(page.getByRole('heading', { name: 'Configure Relay' })).toBeVisible();
    await expectCatalogueSection(page, mode);
    await page.getByRole('combobox', { name: 'Machine', exact: true }).selectOption(MACHINE);
    await page.getByLabel(/^Loopback host port/).fill('41001');
    await page.getByLabel('Display details').selectOption('true');
    await page.getByRole('button', { name: 'Preview exact settings' }).press('Enter');
    await expect(page.getByText('127.0.0.1:41001 → relay:8080')).toBeVisible();
    await expect(page.getByText('127.0.0.1:8080 → relay:8080')).toBeVisible();
    expect(operations).toEqual(['preview']);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-configuration.png`, fullPage: true });
    await page.getByRole('button', { name: 'Prepare review request' }).click();
    await expect(page.getByText(/Open the review in a separate browser session/)).toBeVisible();
    expect(operations).toEqual(['preview', 'prepare']);

    // This synthetic browser impersonates the separate operator session for the review.
    await page.getByRole('link', { name: 'Review request' }).click();
    await expect(page.getByRole('heading', { name: 'Review Relay configuration' })).toBeVisible();
    await expectCatalogueSection(page, mode);
    await expect(page.getByLabel('Authenticator code')).toBeHidden();
    await page.getByRole('button', { name: 'Check machine' }).click();
    await expect(page.getByText('Checked', { exact: true })).toBeVisible();
    const admissionTimes = page.getByRole('region', { name: 'Machine admission' }).locator('time');
    await expect(admissionTimes).toHaveCount(2);
    expect(await admissionTimes.first().innerText()).not.toBe(await admissionTimes.last().innerText());
    await expect(page.getByLabel('Authenticator code')).toBeVisible();
    if (mode.width < 560) {
      await page.getByLabel('Authenticator code').evaluate((input) => input.scrollIntoView({ block: 'center' }));
    }
    await page.screenshot({ path: `${FOLDER}${mode.folder}-review.png`, fullPage: mode.width >= 560 });

    await verifyRecheck(page, mode, operations);
    await page.getByLabel('Authenticator code').fill('123456');
    await page.getByRole('button', { name: 'Approve and queue apply' }).click();
    await expect(page.getByRole('alert')).toContainText('Approval could not be confirmed.');
    await expect(page.getByText(OPERATION, { exact: true })).toBeHidden();
    await expect(page.getByRole('button', { name: 'Approve and queue apply' })).toBeHidden();
    await page.getByRole('button', { name: 'Refresh status' }).click();
    await expect(page.getByText(OPERATION, { exact: true })).toBeVisible();
    await expect(page.getByText('No check', { exact: true })).toBeVisible();
    expect(operations).toEqual(mode.folder === 'phone-dark' || mode.folder === 'desktop-light'
      ? ['preview', 'prepare', 'check', 'check', 'approve']
      : ['preview', 'prepare', 'check', 'approve']);
    if (mode.width < 560) {
      await page.getByText(OPERATION, { exact: true }).evaluate((job) => job.scrollIntoView({ block: 'center' }));
    }
    await page.screenshot({ path: `${FOLDER}${mode.folder}-receipt.png`, fullPage: mode.width >= 560 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}

async function expectCatalogueSection(page: Page, mode: Mode): Promise<void> {
  const sections = page.getByRole('navigation', { name: 'Hosting sections' });
  if (mode.width < breakpoint.compact.maxPx) {
    // A nested page names its section but keeps the parent option available to navigate back.
    const picker = sections.getByRole('combobox', { name: 'Hosting section' });
    await expect(picker).toHaveValue('');
    await expect(picker.locator('option:checked')).toHaveText('Catalogue');
    await expect(picker.locator('option[value="/hosting/catalogue"]')).toBeEnabled();
  } else {
    await expect(sections.getByRole('link', { name: 'Catalogue' })).toHaveAttribute('aria-current', 'page');
  }
}
