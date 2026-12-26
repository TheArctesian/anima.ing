import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const [width, scale, theme] of [[1280, 100, 'dark'], [960, 150, 'light'], [960, 200, 'dark']] as const) {
  test(`TH180: keep the inbox limit together beside Archived at ${scale}% text`, async ({ context, page, watch }, info) => {
    await page.setViewportSize({ width, height: 820 });
    await installDesktopShell(context, EVERY_STATE);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    const archived = inbox.getByRole('button', { name: /^Archived/ });
    const limits = inbox.getByRole('button', { name: /^Limits:/ });
    await expect(limits).toContainText('82 %');
    await page.evaluate(async value => {
      document.documentElement.style.fontSize = value + '%';
      await document.fonts.ready;
    }, scale);
    await page.screenshot({ path: info.outputPath('footer.png'), scale: 'css' });
    await expect(archived).toBeInViewport({ ratio: 1 });
    await expect(limits).toBeInViewport({ ratio: 1 });
    expect(await limits.evaluate(button => {
      const range = document.createRange();
      const label = button.querySelector('span');
      if (!label) throw new Error('Missing limit text');
      range.selectNodeContents(label);
      return range.getClientRects().length;
    })).toBe(1);
    for (const action of [archived, limits]) {
      const right = await action.evaluate(node => node.getBoundingClientRect().right);
      expect(right).toBeLessThanOrEqual(await inbox.evaluate(node => node.getBoundingClientRect().right));
      expect(await action.evaluate(node => node.scrollHeight - node.clientHeight)).toBeLessThanOrEqual(1);
    }
    await limits.press('Enter');
    const panel = page.getByRole('region', { name: 'Limits', exact: true });
    const usage = panel.getByRole('button', { name: 'Agent usage' });
    await expect(usage).toBeVisible();
    await usage.focus();
    await expect(panel).toHaveCSS('opacity', '1');
    await expect(panel).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('open.png'), scale: 'css' });
    await usage.press('Escape');
    await expect(panel).toBeHidden();
    await expect(limits).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}
