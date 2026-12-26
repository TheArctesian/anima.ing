import { expect, test } from '../../test-hub';
import { TERMINAL_TITLE } from '../../synthetic/tunnels';

test.use({ signedIn: true });

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [800, 'light'], [1280, 'dark']] as const) {
  const touch = width < 768;
  test.describe('Terminal search at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 780 }, hasTouch: touch, reducedMotion: touch ? 'reduce' : 'no-preference' });
    test('find the prompt, recover from a miss and return focus without resizing', async ({ page, hub, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      await page.getByRole('button', { name: 'SSH to gpu-box' }).click();
      const session = page.getByRole('region', { name: 'SSH session on gpu-box' });
      const terminal = session.locator('.xterm-helper-textarea');
      await expect(terminal).toBeAttached();
      if (!touch) await expect(page.getByRole('tab', { name: /gpu-box/u })).toContainText(TERMINAL_TITLE);
      if (width === 320 || width === 800) await page.evaluate(async () => {
        document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      });
      const stage = session.locator('.stage');
      // Wait for the moving drawer to be actionable before taking the reference bounds.
      const find = session.getByRole('button', { name: 'Find', exact: true });
      if (!touch) await find.click({ trial: true });
      await page.screenshot({ path: info.outputPath('toolbar.png'), scale: 'css', animations: 'disabled' });
      const bounds = await stage.boundingBox();
      if (touch) await terminal.press('Control+Shift+f');
      else await find.click();
      const bar = session.getByRole('search', { name: 'Find in terminal' });
      const input = bar.getByRole('textbox');
      await expect(input).toBeFocused();
      await expect(input).toHaveValue('');
      await input.fill('absent');
      const status = bar.getByRole('status');
      await expect(status).toHaveText('No match');
      await page.screenshot({ path: info.outputPath('missing.png'), scale: 'css', animations: 'disabled' });
      expect(await bar.evaluate(node => node.clientWidth >= node.scrollWidth)).toBe(true);
      expect(await status.evaluate(node => node.clientWidth >= node.scrollWidth)).toBe(true);
      expect(await stage.boundingBox()).toEqual(bounds);
      await input.fill('ann');
      for (const name of ['Next match', 'Previous match']) {
        const action = bar.getByRole('button', { name });
        await expect(action).toBeInViewport({ ratio: 1 });
        if (touch) {
          expect((await action.boundingBox())?.height).toBeGreaterThanOrEqual(44);
          await action.tap();
        } else await action.click();
      }
      await expect(status).toBeEmpty();
      await input.press('Enter');
      await input.press('Shift+Enter');
      await expect(input).toBeFocused();
      await input.clear();
      await expect(status).toBeEmpty();
      const close = bar.getByRole('button', { name: 'Close find' });
      await expect(close).toBeInViewport({ ratio: 1 });
      if (touch) await close.tap();
      else if (width === 800) await close.press('Escape');
      else await input.press('Escape');
      await expect(bar).toHaveCount(0);
      await expect(terminal).toBeFocused();
      expect(await stage.boundingBox()).toEqual(bounds);
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
