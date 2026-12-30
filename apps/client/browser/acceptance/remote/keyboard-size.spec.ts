import { PALETTES } from '../../../src/lib/palette/palette';
import { standInShell } from '../../design/shell';
import { BEARER_TOKEN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';

test.use({
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, { monitors: ['10', '21'] });
    await hub.signIn();
    await use(hub);
  },
  hasTouch: true, reducedMotion: 'reduce', viewport: { width: 356, height: 740 },
  userAgent: 'Mozilla/5.0 (Linux; Android 15) AppleWebKit/537.36 Mobile',
});

for (const { id: palette } of PALETTES) {
  for (const theme of ['dark', 'light'] as const) {
    test(`MOB-021: OpenDyslexic typing cue fits the keyboard control in ${palette} ${theme}`, async ({ page, hub, watch }, info) => {
      await page.addInitScript(({ palette, theme }) => {
        localStorage.setItem('anima.palette', palette);
        localStorage.setItem('anima.theme', theme);
        localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, { palette, theme });
      await page.goto('/devices');
      const open = page.getByRole('button', { name: 'VNC to mac-mini' });
      await expect(open).toBeVisible();
      await page.evaluate(standInShell, { origin: new URL(page.url()).origin, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
      await open.tap();
      const field = page.getByRole('textbox', { name: 'Type on remote computer' });
      await expect(page.getByRole('combobox', { name: 'Displays' })).toBeVisible();
      await field.tap();
      await expect(page.locator('html')).toHaveAttribute('data-palette', palette);
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      const cue = page.locator('.typing strong');
      await expect(cue).toHaveCSS('font-family', /OpenDyslexic/);
      await page.evaluate(() => document.fonts.ready);
      for (const width of [356, 390]) {
        await page.setViewportSize({ width, height: 740 });
        await expect(field).toBeFocused();
        await expect(page.locator('.typing svg')).toBeInViewport({ ratio: 1 });
        await page.screenshot({ path: info.outputPath('focus-' + String(width) + '.png') });
        await expect(cue).toBeVisible();
        const control = await field.boundingBox();
        const text = await cue.boundingBox();
        if (!control || !text) throw new Error('Missing typing cue');
        expect.soft(text.x + text.width).toBeLessThanOrEqual(control.x + control.width - 8);
      }
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
      expect(watch.pageErrors).toEqual([]);
    });
  }
}
