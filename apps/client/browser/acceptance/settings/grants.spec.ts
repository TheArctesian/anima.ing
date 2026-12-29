import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

async function checkTouchTarget(control: Locator) {
  const box = await control.boundingBox();
  expect(box?.height).toBeGreaterThanOrEqual(44);
  expect(box?.width).toBeGreaterThanOrEqual(44);
}

for (const width of [320, 1280]) {
  test('DS-03: grant pairs keep keyboard focus and values at ' + String(width) + 'px', async ({ page, hub, watch }) => {
    await page.setViewportSize({ width, height: 760 });
    await page.goto('/settings#settings-api-keys');
    await page.getByRole('button', { name: 'Create API key' }).click();
    const dialog = page.getByRole('dialog', { name: 'Create API key' });
    await dialog.getByRole('radio', { name: /^Write/ }).check();
    await dialog.getByRole('radio', { name: 'An AI agent' }).check();
    for (const name of ['Application history', 'Application configuration']) {
      const group = dialog.getByRole('group', { name, exact: true });
      await group.getByRole('checkbox').check();
      const app = group.getByRole('textbox', { name: 'Application UUID' });
      await app.first().fill('first');
      const add = group.getByRole('button', { name: 'Add a pair' });
      if (width === 320) {
        await checkTouchTarget(group.getByRole('checkbox').locator('..'));
        await checkTouchTarget(add);
        await checkTouchTarget(app.first());
      }
      for (let n = 2; n <= 8; n++) {
        if (width === 320) await add.tap();
        else await add.press('Enter');
        await expect(app).toHaveCount(n);
        await expect(app.last()).toBeFocused();
        await app.last().fill('app-' + String(n));
      }
      await expect(add).toHaveCount(0);
      const remove = (n: number) => group.getByRole('button', { name: 'Remove pair ' + String(n), exact: true });
      if (width === 320) await checkTouchTarget(remove(4));
      await remove(4).press('Enter');
      await expect(app.nth(3)).toBeFocused();
      await expect(app.nth(3)).toHaveValue('app-5');
      await expect(add).toBeVisible();
      for (let n = 7; n >= 2; n--) {
        await remove(n).press('Enter');
        await expect(app).toHaveCount(n - 1);
        await expect(app.last()).toBeFocused();
      }
      await expect(app.first()).toHaveValue('first');
      await expect(app.first()).toBeInViewport();
      await expect(app.first().locator('..')).toBeInViewport({ ratio: 1 });
      await expect(group.getByRole('button', { name: /Remove pair/ })).toHaveCount(0);
      await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
    }
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await expect(dialog).toBeHidden();
    expect(hub.recording.where({ operation: 'CreateApiKey' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
