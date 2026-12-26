import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { activityFixture, actor } from './fixtures/activity';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h158/', import.meta.url));
for (const mode of [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1440, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'narrow-dark' },
] satisfies readonly Mode[]) {
  test(`H158 application history at ${mode.width}px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    await activityFixture(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    const application = page.locator(`tr.summary[data-selection-id="${inventory.managed}"]`);
    await application.getByRole('button', { name: 'mosaic on atlas', exact: true }).press('Enter');
    const history = page.getByRole('region', { name: 'Application history' });
    const rows = history.getByRole('listitem');
    await expect(rows).toHaveCount(4);
    await expect(rows.nth(0)).toContainText('Running');
    await expect(rows.nth(1)).toContainText('Back to earlier images');
    await expect(rows.nth(1)).toContainText(actor);
    await expect(rows.nth(2)).toContainText('limit_disk');
    await expect(rows.nth(3)).toContainText('Install');
    await page.evaluate(() => document.fonts.ready);
    await history.evaluate((panel) => { panel.scrollIntoView({ block: 'center' }); });
    expect(await history.evaluate((panel) => panel.scrollWidth <= panel.clientWidth)).toBe(true);
    const columns = await rows.locator('.state').evaluateAll((states) => states.map((state) => state.getBoundingClientRect().left));
    expect(new Set(columns).size).toBe(1);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-history.png` });
  });
}
