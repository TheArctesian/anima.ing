import { contrastRatio } from '../../../../design/src/contrast';
import { PALETTES } from '../../src/lib/palette/palette';
import { expect, test } from '../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const { id: palette } of PALETTES) {
  for (const theme of ['dark', 'light'] as const) {
    test(`DS-06 UI-002: readable filter counts in ${palette} ${theme}`, async ({ page }, info) => {
      await page.addInitScript(({ palette, theme }) => {
        localStorage.setItem('anima.palette', palette);
        localStorage.setItem('anima.theme', theme);
      }, { palette, theme });
      await page.goto('/hosting');
      const group = page.getByRole('radiogroup', { name: 'Show', exact: true });
      const all = group.getByRole('radio', { name: /^All/ });
      await expect(all).toBeChecked();
      await expect(all.locator('.count')).toHaveText(/^[1-9]\d*$/u);
      await expect(page.locator('html')).toHaveAttribute('data-palette', palette);
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      await group.screenshot({ path: info.outputPath(`${palette}-${theme}.png`) });

      for (const checked of [true, false]) {
        const count = group.getByRole('radio', { checked }).first().locator('.count');
        await expect(count).toHaveCSS('font-variant-numeric', 'tabular-nums');
        const { foreground, background } = await count.evaluate((node) => {
          const button = node.closest('button');
          const track = node.closest('[role="radiogroup"]');
          const paint = document.createElement('canvas').getContext('2d');
          if (!button || !track || !paint) throw new Error('Cannot sample the segmented filter');
          // Resolve CSS colour mixes and paint the transparent unchecked button over its track.
          const hex = (): string => {
            const pixel = paint.getImageData(0, 0, 1, 1).data;
            return '#' + [...pixel.slice(0, 3)].map((n) => n.toString(16).padStart(2, '0')).join('');
          };
          for (const layer of [track, button, node]) {
            paint.fillStyle = getComputedStyle(layer).backgroundColor;
            paint.fillRect(0, 0, 1, 1);
          }
          const background = hex();
          paint.fillStyle = getComputedStyle(node).color;
          paint.fillRect(0, 0, 1, 1);
          return { foreground: hex(), background };
        });
        expect(contrastRatio(foreground, background), checked ? 'selected' : 'unselected').toBeGreaterThanOrEqual(4.5);
      }

      await all.press('ArrowRight');
      const next = group.getByRole('radio', { name: /^Needs you/ });
      await expect(next).toBeChecked();
      await expect(next).toBeFocused();
    });
  }
}
