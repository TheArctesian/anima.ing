import { contrastRatio } from '../../../../design/src/contrast';
import { PALETTES } from '../../src/lib/palette/palette';
import { expect, test } from '../test-hub';

test.use({ signedIn: true });

test('DS-04: Tab reaches the native machine picker with the search field’s focus treatment', async ({ page }) => {
  await page.goto('/hosting');
  const row = page.getByRole('toolbar', { name: /Find an application/ });
  const search = row.getByRole('searchbox');
  const machine = row.getByRole('combobox', { name: 'Machine' });
  await search.focus();
  await expect(search).toHaveCSS('outline-style', 'solid');
  const focus = await search.evaluate((node) => {
    const style = getComputedStyle(node);
    return { ring: style.outlineColor, width: style.outlineWidth, surface: style.backgroundColor, height: style.height };
  });
  await page.keyboard.press('Tab');
  await expect(machine).toBeFocused();
  await expect(machine).toHaveCSS('background-color', focus.surface);
  await expect(machine).toHaveCSS('height', focus.height);
  await expect(machine).toHaveCSS('outline-style', 'solid');
  await expect(machine).toHaveCSS('outline-width', focus.width);
  await expect(machine).toHaveCSS('outline-color', focus.ring);
  await expect(machine).toHaveCSS('border-top-color', focus.ring);
  await page.keyboard.press('Shift+Tab');
  await expect(search).toBeFocused();
});

test('DS-04: disabled state includes the leading icon and trailing chevron', async ({ page }) => {
  await page.goto('/hosting');
  const row = page.getByRole('toolbar', { name: /Find an application/ });
  const search = row.getByRole('searchbox');
  const machine = row.getByRole('combobox', { name: 'Machine' });
  // Exercise the native disabled state independently of the toolbar’s data loading.
  const controls = [
    [search, row.locator('.lead')],
    [machine, row.locator('label').filter({ hasText: 'Machine' }).locator('.chevron')],
  ] as const;
  for (const [control, icon] of controls) {
    await expect(icon).toHaveCSS('opacity', '1');
    await control.evaluate((node) => { node.setAttribute('disabled', ''); });
    await expect(control).toBeDisabled();
    const opacity = await control.evaluate((node) => getComputedStyle(node).opacity);
    expect(Number(opacity)).toBeLessThan(1);
    await expect(icon).toHaveCSS('opacity', opacity);
    // Temporarily include the decoration in hit testing to check its actual paint order.
    const above = await icon.evaluate((node) => {
      const { x, y, width, height } = node.getBoundingClientRect();
      node.style.pointerEvents = 'auto';
      const hit = document.elementFromPoint(x + width / 2, y + height / 2);
      node.style.removeProperty('pointer-events');
      return node.contains(hit);
    });
    expect(above).toBe(true);
  }
});

for (const { id: palette } of PALETTES) {
  for (const theme of ['dark', 'light'] as const) {
    test(`UI-002: search placeholder contrast in ${palette} ${theme}`, async ({ page }, info) => {
      await page.addInitScript(({ palette, theme }) => {
        localStorage.setItem('anima.palette', palette);
        localStorage.setItem('anima.theme', theme);
      }, { palette, theme });
      await page.goto('/hosting');
      const row = page.getByRole('toolbar', { name: /Find an application/ });
      const search = row.getByRole('searchbox');
      await expect(search).toBeVisible();
      await expect(page.locator('html')).toHaveAttribute('data-palette', palette);
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      await expect(search).toHaveAttribute('placeholder', /\S/);
      await expect(search).toHaveValue('');
      const colours = await search.evaluate(node => {
        const ink = getComputedStyle(node, '::placeholder');
        const context = document.createElement('canvas').getContext('2d');
        if (!context) throw new Error('Cannot read search colours');
        // Nord mixes colours in sRGB. Read the painted channels across CSS serializations.
        const paint = (colour: string) => {
          context.fillStyle = colour;
          context.fillRect(0, 0, 1, 1);
          const rgb = context.getImageData(0, 0, 1, 1).data.slice(0, 3);
          return '#' + Array.from(rgb, value => value.toString(16).padStart(2, '0')).join('');
        };
        const background = paint(getComputedStyle(node).backgroundColor);
        return { background, foreground: paint(ink.color), opacity: ink.opacity };
      });
      expect(colours.opacity).toBe('1');
      expect(contrastRatio(colours.foreground, colours.background)).toBeGreaterThanOrEqual(4.5);
      await row.screenshot({ path: info.outputPath('toolbar.png'), animations: 'disabled' });
    });
  }
}
