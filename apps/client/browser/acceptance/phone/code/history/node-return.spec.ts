import type { Locator } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';

const android = 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36';
const desktop = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36';
test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', viewport: { width: 360, height: 800 } });

async function touch(control: Locator) {
  await expect(control).toBeInViewport({ ratio: 1 });
  const target = await control.evaluate(el => {
    const { x, y, width, height } = el.getBoundingClientRect();
    return { width, height, hit: el.contains(document.elementFromPoint(x + width / 2, y + height / 2)) };
  });
  expect(target.width).toBeGreaterThanOrEqual(44);
  expect(target.height).toBeGreaterThanOrEqual(44);
  expect(target.hit).toBe(true);
}

for (const [device, userAgent] of [['Android', android], ['iPhone', IPHONE]] as const) {
  test.describe(device + ' mobile Code workspace', () => {
    test.use({ userAgent });
    test('manage nodes from a launch dialog and History without losing the draft', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.goto('/code?new');
      const input = page.getByRole('textbox', { name: 'First prompt' });
      const draft = 'Review the new workspace.';
      await input.fill(draft);
      const choose = page.getByRole('button', { name: 'Choose project' });
      const history = page.getByRole('button', { name: 'History', exact: true });
      const node = page.getByRole('region', { name: 'Code on a node' });
      const back = node.getByRole('button', { name: 'Close and return to Code' });
      const refresh = node.getByRole('button', { name: 'Refresh nodes' });
      for (const viaHistory of [false, true]) {
        const trigger = viaHistory ? history : choose;
        if (!viaHistory) await trigger.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await trigger.tap();
        const dialog = page.getByRole('dialog', { name: viaHistory ? 'History' : 'Project & agent' });
        await expect(dialog).toBeVisible();
        await expectPhoneFrame(page);
        await dialog.getByRole('button', { name: viaHistory ? 'Code on a node' : /^Managed workspace/ }).tap();
        await expect(dialog).toHaveCount(0);
        await expect(node).toBeVisible();
        await expectPhoneFrame(page);
        await expect(refresh).toBeEnabled();
        if (viaHistory) {
          await page.setViewportSize({ width: 320, height: 700 });
          await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        }
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ path: info.outputPath(viaHistory ? 'history.png' : 'project.png'), scale: 'css', animations: 'disabled' });
        await expect(node.locator('[data-tauri-drag-region]')).toHaveCount(0);
        await touch(node.getByRole('combobox', { name: 'Workspace' }));
        await touch(back);
        await touch(refresh);
        const settings = node.getByRole('button', { name: 'Close settings' });
        await touch(settings);
        await settings.tap();
        await expect(node.getByRole('complementary', { name: 'Execution location' })).toHaveCount(0);
        await expectPhoneFrame(page);
        await back.tap();
        await expect(input).toHaveValue(draft);
        await expectPhoneFrame(page);
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('narrow touchscreen desktop', () => {
  test.use({ userAgent: desktop });
  test('retains the desktop window and Code controls at the same width', async ({ page, context, watch }, info) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.goto('/code?new');
    await expect(page.getByRole('group', { name: 'Code and Chat modes' })).toBeVisible();
    const frame = page.getByRole('group', { name: 'Window', exact: true });
    await expect(frame.getByRole('button')).toHaveCount(3);
    await expect(frame.getByRole('button', { name: 'Close window' })).toBeInViewport();
    await page.screenshot({ path: info.outputPath('desktop.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
});
