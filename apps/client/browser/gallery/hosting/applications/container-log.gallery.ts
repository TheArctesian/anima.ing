import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting-log/', import.meta.url));

for (const mode of MODES.filter((choice) => !choice.dyslexic)) {
  test.describe(`h80-log-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Hosting gallery is opt-in.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('operator snapshot', async ({ page }) => {
      await page.context().addInitScript((stored) => {
        for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context(), {});
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting`);
      const openLog = page.getByRole('button', { name: 'Log of ollama' });
      await expect(openLog).toBeVisible();
      await openLog.click();
      const snapshot = page.getByRole('region', { name: 'Log of ollama' });
      await expect(snapshot.getByText('Snapshot · up to 200 lines · received')).toBeVisible();
      const lines = snapshot.getByRole('listitem');
      await expect(lines).toHaveCount(12);
      await snapshot.getByRole('radio', { name: 'Warning' }).click();
      await expect(lines).toHaveCount(3);
      expect(hub.recording.where({ operation: 'ContainerLog' })).toHaveLength(1);
      await snapshot.getByRole('button', { name: 'Refresh' }).click();
      await expect(lines).toHaveCount(3);
      await expect.poll(() => hub.recording.where({ operation: 'ContainerLog' }).length).toBe(2);
      await snapshot.getByRole('radio', { name: 'All' }).click();
      await expect(lines).toHaveCount(12);
      await page.evaluate(() => document.fonts.ready);
      await snapshot.scrollIntoViewIfNeeded();
      await page.mouse.move(4, 4);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/operator-snapshot.png` });
    });
  });
}
