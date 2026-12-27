import { expect, test } from '../../../test-hub';

for (const width of [320, 390]) {
  test.describe('Applications total at ' + String(width), () => {
    test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true, viewport: { width, height: 844 } });
    test('HSE-019: reach unhealthy applications across machines after narrowing Containers', async ({ page, watch }) => {
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
      await page.goto(width === 320 ? '/hosting' : '/hosting?show=needs-you');
      const overview = page.getByRole('region', { name: 'Overview', exact: true });
      const total = overview.getByRole('link', { name: /Applications running/ });
      const toolbar = page.getByRole('toolbar', { name: /^Find/ });
      const search = toolbar.getByRole('searchbox');
      const machine = toolbar.getByRole('combobox', { name: 'Machine' });
      const attention = toolbar.getByRole('radio', { name: /^Needs you/ });
      const app = page.getByRole('button', { name: 'ollama on gpu-box', exact: true });
      await expect(app).toBeVisible();
      await page.getByRole('radio', { name: 'Containers', exact: true }).press('Space');
      await expect(page.getByRole('radio', { name: 'Containers', exact: true })).toBeChecked();
      await toolbar.getByRole('radio', { name: /^All/ }).press('Space');
      await machine.selectOption({ label: 'build-box' });
      await search.fill('missing-container');
      await expect(app).toHaveCount(0);
      await expect(total).toBeVisible();
      if (width === 320) await total.press('Enter');
      else await total.tap();
      await expect(page).toHaveURL('/hosting?show=needs-you');
      await page.screenshot({ path: test.info().outputPath('activated.png'), scale: 'css', animations: 'disabled' });
      await expect(search).toHaveValue('');
      await expect(machine).toHaveValue('');
      await expect(attention).toBeChecked();
      await expect(page.getByRole('radio', { name: 'Applications', exact: true })).toBeChecked();
      await expect(app).toBeVisible();
      await app.scrollIntoViewIfNeeded();
      await page.screenshot({ path: test.info().outputPath('result.png'), scale: 'css', animations: 'disabled' });
      if (width === 320) await app.press('Enter');
      else await app.tap();
      const dialog = page.getByRole('dialog', { name: 'ollama' });
      await expect(dialog).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(dialog).toBeHidden();
      await expect(app).toBeFocused();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
